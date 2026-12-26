package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) lockOptions(opts ir.LockOptions) string {
	flag := func(x ir.Expr) string {
		if x == nil {
			return "false"
		}
		return e.expr(x, natural)
	}
	token := e.none
	if opts.Token != nil {
		token = e.expr(opts.Token, owned)
	}
	return fmt.Sprintf("::zrrt::refs::LockOptions { immediate: %s, poisoned_error: %s, token: %s }", flag(opts.Immediate), flag(opts.PoisonedError), token)
}

func (e *emitter) lockPermit(l *ir.Lock, key, exit string, views []lockView) string {
	permit := e.fresh("permit")
	acquire := key + ".__zr_lock()"
	if u := l.Options.Until; u != nil {
		acquire = e.lockUntil(u, key, views)
	} else if e.usesTasks && !l.Options.AlwaysImmediate() {
		future := key + ".__zr_lock_async()"
		if e.async {
			acquire = future + ".await"
		} else {
			acquire = e.blockOnCallback(future)
		}
	}
	failure := "break '" + exit
	if l.Value {
		failure += " ::std::result::Result::Err(" + e.basicError(e.stringType+"::from(msg)") + ")"
	}
	e.line("let %s = match %s { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => %s };", permit, acquire, failure)
	return permit
}

func (e *emitter) lockBody(l *ir.Lock) {
	if l.Value {
		e.line("::std::result::Result::<_, %s>::Ok({", e.errorName())
		e.ind++
		e.rescueValue(l.Body, l.T, l.Label)
		e.ind--
		e.line("})")
	} else {
		e.stmt(l.Body)
	}
}

// El permiso guarda la caja. Un solo re-préstamo de Held permite separar
// campos hermanos y deja a Rust terminar cada préstamo en su último uso.
func (e *emitter) lockValue(l *ir.Lock, c ctx) string {
	if rescue := l.Body.Rescue; rescue != nil {
		// La guarda debe destruirse al cruzar el límite del fallo, antes
		// de que el manejador vuelva a intentar tomar la misma portilla.
		body, inner := *l.Body, *l
		body.Rescue, inner.Body = nil, &body
		code := e.buffered(func() {
			e.line("{")
			e.ind++
			e.protected(l.Type(), func() {
				e.line("%s", e.lockValue(&inner, natural))
			}, func(payload string) {
				e.line("let %s = crate::%s::caught_error(%s);", rescueBinding(rescue.Error.Name), e.runtime, payload)
				handler := *l
				handler.Body = rescue.Body
				e.lockBody(&handler)
			})
			e.ind--
			e.line("}")
		})
		return e.valueAdapt(strings.TrimSpace(code), l.Type(), c)
	}
	code := e.buffered(func() {
		exit := e.fresh("acquire")
		e.line("'%s: {", exit)
		e.ind++

		// Guardar todos los operandos antes de ordenar o tomar una palabra.
		// Las portillas congeladas ni siquiera necesitan entrar al grupo.
		var views []lockView
		var keys []string
		var checks, custom []string
		withOptions := l.Options != (ir.LockOptions{})
		group := len(l.Targets) > 1 || withOptions || l.Token != nil || l.Key != nil || l.Active != nil
		list := ""
		writer := false
		for _, t := range l.Targets {
			group = group || t.Custom != nil
			writer = writer || t.Write || t.Keys != nil
			if t.Keys != nil && list == "" {
				list = e.fresh("targets")
				e.line("let mut %s = ::std::vec![];", list)
				group = true
			}
		}
		for _, t := range l.Targets {
			switch {
			case t.Custom != nil:
				name := e.fresh("custom")
				e.line("let %s = &(%s);", name, e.readPlace(t.Custom))
				custom = append(custom, name+"."+e.funcName(t.Protocol))
				continue
			case t.Keys != nil:
				e.extendKeys(list, t.Keys)
				for _, member := range ir.Destinations(t.Members()) {
					if place := e.keyChecks[member]; place != "" {
						checks = append(checks, place)
					}
					if member.Port != nil {
						views = append(views, lockView{member, member.Saved, e.fresh("locked")})
					}
				}
				continue
			case t.Global != nil:
				if addr := t.Address.(*ir.Address); indexedPlace(addr.X) {
					checks = append(checks, e.lockGlobalPlace(addr.X))
				}
				key := e.fresh("key")
				e.line("let %s = %s.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();", key, e.qualified(t.Global))
				keys = append(keys, key)
			case t.Address != nil:
				group = true
				key := e.fresh("address")
				e.line("let %s = %s;", key, e.lockAddress(t.Address))
				keys = append(keys, key)
			default:
				name, key := e.fresh("locked"), e.fresh("port")
				e.lockPort(t, key)
				views = append(views, lockView{t, key, name})
				if !t.Frozen {
					keys = append(keys, key)
				}
			}
			if group && !t.Frozen && (t.Port != nil || t.Global != nil) {
				keys[len(keys)-1] += ".__zr_target()"
			}
			if list != "" && len(keys) > 0 {
				e.line("%s.push(%s);", list, keys[0])
				keys = nil
			}
		}
		permit := ""
		if len(custom) > 0 {
			if list == "" && len(keys) > 0 {
				list = "::std::vec![" + strings.Join(keys, ", ") + "]"
			}
			permit = e.customPermit(l, exit, list, custom, views)
		} else if len(keys) != 0 || list != "" || l.Token != nil || l.Key != nil || l.Active != nil || withOptions {
			var key string
			if group {
				key = e.fresh("group")
				opts := ""
				if withOptions {
					opts = ".__zr_options(" + e.lockOptions(l.Options) + ")"
				}
				if list == "" {
					list = "::std::vec![" + strings.Join(keys, ", ") + "]"
				}
				e.line("let %s = ::zrrt::refs::Group::new(%s)%s;", key, list, opts)
			} else {
				key = keys[0]
			}
			permit = e.lockPermit(l, key, exit, views)
		}
		if l.Active != nil {
			e.line("let mut %s = %s.__zr_active();", ident(l.Active.Name), permit)
		}
		if l.Key != nil {
			e.line("let %s = %s.__zr_key();", ident(l.Key.Name), permit)
		}
		if l.Token != nil {
			e.line("let %s = %s.__zr_token();", ident(l.Token.Name), permit)
		}
		for _, place := range checks {
			e.line("{ let _ = &(%s); }", place)
		}
		loanCount := len(e.lockLoans)
		previous := map[*ir.Var]string{}
		for _, v := range views {
			previous[v.target.Value] = e.captureNames[v.target.Value]
		}
		for _, v := range views {
			source, arg := permit, ""
			if group {
				source, arg = v.key, "&"+permit
			}
			switch {
			case v.target.Frozen:
				e.line("let %s = %s.__zr_get();", v.name, v.key)
			case len(v.target.Reentries) > 0:
				method := "__zr_get"
				if v.target.Write {
					method += "_mut"
				}
				get := source + "." + method + "(" + arg + ")"
				e.lockLoans = append(e.lockLoans, lockLoan{v.target, get})
				e.captureNames[v.target.Value] = "(*" + get + ")"
				continue
			case v.target.Write:
				e.line("let %s = &mut *%s.__zr_get_mut(%s);", v.name, source, arg)
			default:
				e.line("let %s = &*%s.__zr_get(%s);", v.name, source, arg)
			}
			e.captureNames[v.target.Value] = "(*" + v.name + ")"
		}
		prior := e.async
		// Con el permiso tomado nada se suspende: un lock de dentro bloquea
		// el hilo, así que el permiso nunca cruza un await.
		e.async = false
		if writer {
			e.line("let %s = %s.__zr_body();", e.generatedName(permit+"_body"), permit)
		}
		e.lockBody(l)
		e.lockLoans = e.lockLoans[:loanCount]
		for v, name := range previous {
			if name == "" {
				delete(e.captureNames, v)
			} else {
				e.captureNames[v] = name
			}
		}
		e.async = prior
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), l.Type(), c)
}

// El índice tiene efectos de cabecera. La comprobación de límites espera
// al permiso para no leer la global mientras otra tarea la modifica.
func (e *emitter) lockGlobalPlace(x ir.Expr) string {
	switch v := x.(type) {
	case *ir.Index:
		base := e.lockGlobalPlace(v.X)
		index := e.temp()
		e.line("let %s = (%s) as usize;", index, e.expr(v.At, natural))
		return projectedPlace("("+base+")["+index+"]", v.T)
	case *ir.FieldRef:
		return e.fieldPlace(e.lockGlobalPlace(v.X), v.X.Type(), v.Field, false)
	case *ir.Unwrap:
		return "(" + e.lockGlobalPlace(v.X) + ").as_ref().unwrap()"
	}
	return e.readPlace(x)
}

func (e *scanState) scanLock(x *ir.Lock) {
	e.scanVariable(x.Key)
	e.scanVariable(x.Active)
	if u := x.Options.Until; u != nil {
		e.scanExpr(u.Timeout)
		e.scanExpr(u.Cancel)
		e.scanExpr(u.Condition)
	}
	e.scanExpr(x.Options.Immediate)
	e.scanExpr(x.Options.PoisonedError)
	e.scanExpr(x.Options.Token)
	if x.Token != nil {
		e.scanVariable(x.Token)
	}
	for _, target := range x.Targets {
		e.scanExpr(target.Expr())
		if target.Value != nil {
			e.scanVariable(target.Value)
		}
		if target.Address != nil {
			e.usesGlobalLocks = true
		}
	}
	e.needsZrrt, e.usesHandles = true, true
	e.scanStmt(x.Body)
}
