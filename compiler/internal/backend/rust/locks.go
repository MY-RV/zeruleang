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

func (e *emitter) lockPermit(l *ir.Lock, key, exit, options string, views []lockView) string {
	permit := e.fresh("permit")
	acquire := key + ".__zr_lock()"
	if u := l.Options.Until; u != nil {
		acquire = e.lockUntil(u, key, options, views)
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
		var checks []string
		withOptions := l.Options != (ir.LockOptions{})
		group := len(l.Targets) > 1 || withOptions || l.Token != nil
		for _, t := range l.Targets {
			switch {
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
				e.line("let %s = ::zrrt::refs::Target::address((%s).addr());", key, e.expr(t.Address, natural))
				keys = append(keys, key)
			default:
				name, key := e.fresh("locked"), e.fresh("port")
				if f := ir.PortProjection(t.Port); f != nil {
					e.line("let %s = &(%s);", key, e.readPlace(f.X))
					if !t.Frozen {
						e.line("let %s = %s.__zr_%s();", key, key, f.Field.Name)
					}
				} else {
					e.line("let %s = &(%s);", key, e.readPlace(t.Port))
				}
				views = append(views, lockView{t, key, name})
				if !t.Frozen {
					keys = append(keys, key)
				}
			}
			if group && !t.Frozen && (t.Port != nil || t.Global != nil) {
				keys[len(keys)-1] += ".__zr_target()"
			}
		}
		permit := ""
		if len(keys) != 0 || l.Token != nil || withOptions {
			var key, options string
			if group {
				key = e.fresh("group")
				opts := ""
				if withOptions {
					options = e.lockOptions(l.Options)
					if l.Options.Until != nil {
						name := e.fresh("options")
						e.line("let %s = %s;", name, options)
						options = name
					}
					opts = ".__zr_options(" + options + ")"
				}
				e.line("let %s = ::zrrt::refs::Group::new(::std::vec![%s])%s;", key, strings.Join(keys, ", "), opts)
			} else {
				key = keys[0]
			}
			permit = e.lockPermit(l, key, exit, options, views)
		}
		if l.Token != nil {
			e.line("let %s = %s.__zr_token();", ident(l.Token.Name), permit)
		}
		for _, place := range checks {
			e.line("let _ = &(%s);", place)
		}
		loanCount := len(e.lockLoans)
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
		e.lockBody(l)
		e.lockLoans = e.lockLoans[:loanCount]
		for _, v := range views {
			delete(e.captureNames, v.target.Value)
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
