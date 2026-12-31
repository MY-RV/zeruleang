// Emisión de expresiones IR (recorrido principal).
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// ---- expresiones ----

// ctx: qué forma de string pide quien usa la expresión.
type ctx int

const (
	natural     ctx = iota // lo que salga (println!, comparaciones ==)
	owned                  // String (guardar, devolver)
	view                   // &str (pasar a un parámetro)
	asStr                  // &str para comparar con < >
	viewStorage            // representación sin adaptar de una vista devuelta
	discarded              // el resultado no sale de la sentencia
)

// adapt convierte un String recién creado al ctx pedido.
func adapt(code string, c ctx, atomic bool) string {
	switch c {
	case view:
		return "&" + code
	case asStr:
		if !atomic {
			code = "(" + code + ")"
		}
		return code + ".as_str()"
	}
	return code
}

func (e *emitter) expr(x ir.Expr, c ctx) string {
	x = e.captureExpr(x)
	if containerView(x) {
		return e.containerRead(x, c)
	}
	if len(e.lockLoans) != 0 && (c == natural || c == owned) && ir.IsPrimitive(x.Type()) && ir.IsCopy(x.Type()) && e.inlineLockPlace(x) {
		// Copiar antes de evaluar el siguiente operando o de entrar a la llamada.
		tmp := e.temp()
		return "{ let " + tmp + " = " + e.readPlace(x) + "; " + tmp + " }"
	}
	switch x := x.(type) {
	case *ir.AsmExec:
		return e.asmExec(x, c)
	case *ir.AsmArch:
		return e.asmArch(x)
	case *ir.AsmHas:
		return asmHas(x)
	case *ir.RawMem:
		return e.rawMem(x, c)
	case *ir.PointerCall:
		return e.pointerCall(x, c)
	case *ir.Address:
		return e.valueAdapt(e.address(x), x.Type(), c)
	case *ir.Deref:
		return e.valueAdapt(e.pointerPlace(x, false), x.Type(), c)
	case *ir.Slice:
		return e.slice(x, c)
	case *ir.StringCall:
		return e.textCall(x, c)
	case *ir.HandleNew:
		return e.handleNew(x)
	case *ir.LockKeys:
		return e.keysExpr(x, "", x.Type(), c)
	case *ir.ManualLock:
		return e.manualLock(x)
	case *ir.ActiveField:
		return e.activeField(x, c)
	case *ir.Poison:
		return e.poison(x, c)
	case *ir.Lock:
		return e.lockValue(x, c)
	case *ir.Generator:
		return e.valueAdapt(e.generatorExpr(x), x.T, c)
	case *ir.GroupViews:
		return e.groupViews(x, c)
	case *ir.ViewBlock:
		return e.viewBlock(x, c)
	case *ir.ViewValue:
		if x.InContainer || c == view || c == viewStorage && !x.Mixed {
			return e.borrowedValue(x.X)
		}
		return e.expr(x.X, c)
	case *ir.Task:
		return e.taskExpr(x)
	case *ir.CancelCall:
		return e.cancelCall(x, c)
	case *ir.TaskJoin:
		return e.taskJoin(x, c)
	case *ir.AtomicCall:
		return e.atomicCall(x, c)
	case *ir.DateCall:
		return e.dateCall(x, c)
	case *ir.TimeCall:
		return e.timeCall(x, c)
	case *ir.TaskSleep:
		return e.taskSleep(x, c)
	case *ir.TaskUntil:
		return e.taskUntil(x, c)
	case *ir.TaskCombine:
		return e.taskCombine(x)
	case *ir.Arrow:
		return e.arrowValue(x, c)
	case *ir.FuncRef:
		return e.funcRef(x)
	case *ir.Invoke:
		return e.invoke(x, c)
	case *ir.CompositeText:
		return adapt(e.compositeText(x.X, x.Format.Waits(), x.Views), c, false)
	case *ir.Stringify:
		return e.stringifyExpr(x, c)
	case *ir.UnionConvert:
		return e.unionConvert(x, c)
	case *ir.UnionTest:
		return e.unionTest(x)
	case *ir.UnionValue:
		return e.unionValue(x)
	case *ir.NumberWiden:
		return e.rustType(x.T, false) + "::from(" + e.expr(x.X, natural) + ")"
	case *ir.ResultOpen:
		return e.openResult(x, c)
	case *ir.ResultValue:
		return e.resultValue(x, c)
	case *ir.NumberLookup:
		return e.valueAdapt(e.numberLookup(x), x.Type(), c)
	case *ir.UnionLookup:
		return e.valueAdapt(e.unionLookup(x), x.Type(), c)
	case *ir.InterfaceValue:
		return e.interfaceValue(x, c)
	case *ir.IteratorValue:
		return e.iteratorValue(x, c)
	case *ir.GetResult:
		return e.lookupResult(x, c)
	case *ir.MissingError:
		return e.valueAdapt("(if "+e.varName(x.Get.Var)+" { "+e.none+" } else { "+e.some+"("+e.missingError(x.Key)+") })", x.Type(), c)
	case *ir.ProcessCall:
		switch x.Name {
		case "args":
			return e.valueAdapt("crate::"+e.runtime+"::process_args()", x.Type(), c)
		case "env":
			return e.valueAdapt("crate::"+e.runtime+"::process_env("+e.expr(x.Arg, asStr)+")", x.Type(), c)
		}
		return "::std::process::exit(" + e.expr(x.Arg, natural) + ")"
	case *ir.Raise:
		if ir.IsError(x.X.Type()) {
			return "crate::" + e.runtime + "::raise(" + e.expr(x.X, owned) + ")"
		}
		return "crate::" + e.runtime + "::fail(&(" + e.expr(x.X, natural) + ").to_string())"
	case *ir.Checked:
		return e.checkedValue(x, c)
	case *ir.OptionalField:
		return e.optionalField(x, c)
	case *ir.OptionalCall:
		return e.optionalCall(x, c)
	case *ir.BlockExpr:
		code := e.buffered(func() { e.line("{"); e.ind++; e.rescueValue(x.Body, x.T, x.Label); e.ind--; e.line("}") })
		return e.valueAdapt(strings.TrimSpace(code), x.T, c)
	case *ir.GroupValue:
		return e.groupValue(x, c)
	case *ir.EnumCase:
		return e.declarationName(x.Enum) + "::" + ident(x.Name)
	case *ir.EnumValues:
		return e.enumValues(x, c)
	case *ir.ReadLine:
		return e.valueAdapt("crate::"+e.runtime+"::read_line()", x.Type(), c)
	case *ir.EnumData:
		code, _ := e.enumTablePlace(x)
		return e.enumTableRead(code, x.T, c)
	case *ir.EnumLookup:
		return e.valueAdapt(e.enumLookup(x), x.Type(), c)
	case *ir.Switch:
		return e.switchExpr(x, c)
	case *ir.MemCreate:
		return e.memCreate(x, c)
	case *ir.MemAlloc:
		return e.memAlloc(x, c)
	case *ir.ArrayNew:
		return e.arrayNew(x, c)
	case *ir.ArrayCall:
		return e.arrayCall(x, c)
	case *ir.IterableCall:
		return e.iterableCall(x, c)

	case *ir.ArrayLit:
		return e.arrayLit(x, c)
	case *ir.Index:
		return e.index(x, c)
	case *ir.Len:
		return "((" + e.expr(x.X, natural) + ").len())"
	case *ir.Push:
		// Evaluar el valor antes de tomar el préstamo exclusivo del destino.
		v := e.temp()
		indices, receiver := e.placeCode(x.X)
		return "{ " + indices + "let " + v + " = " + e.expr(x.Value, owned) + "; (" + receiver + ").push(" + v + "); }"
	case *ir.ConstantRef:
		return "(" + e.expr(x.Decl.Value, c) + ")"
	case *ir.Const:
		return constText(x)
	case *ir.Str:
		return e.textLiteral(x, c)
	case *ir.Interp:
		return e.interp(x, c)
	case *ir.VarRef:
		return e.varRef(x, c)
	case *ir.FieldRef:
		return e.fieldRef(x, c)
	case *ir.StructLit:
		return e.structLit(x)
	case *ir.Coalesce:
		return e.coalesce(x, c)
	case *ir.Call:
		return e.call(x, c)
	case *ir.Binary:
		return e.binary(x, c)
	case *ir.Unary:
		return e.unary(x)
	case *ir.Cond:
		return e.cond(x, c)
	case *ir.Clone:
		return e.cloneExpr(x, c)
	case *ir.Nil:
		return e.nilValue(x, c)
	case *ir.Some:
		return e.someValue(x, c)
	case *ir.OptionalTruth:
		return e.optionalTruth(x)
	case *ir.AlwaysTrue:
		return "{ let _ = " + e.expr(x.X, natural) + "; true }"
	case *ir.ChoiceTruth:
		return e.choiceTruth(x.X.Type(), "&("+e.expr(x.X, natural)+")", ir.ProjectedViews(x.X))
	case *ir.HasValue:
		return "(" + e.expr(x.X, natural) + ").is_some()"
	case *ir.Unwrap:
		return e.unwrap(x, c)
	case *ir.ErrorValue:
		return e.valueAdapt(e.basicError("("+e.expr(x.Msg, view)+").to_string()"), x.Type(), c)
	case *ir.TupleValue:
		return e.tupleValue(x, c)
	}
	panic(fmt.Sprintf("expr %T", x))
}
