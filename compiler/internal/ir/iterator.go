package ir

// NextElement returns the element of a method that implements the iterator protocol.
func NextElement(fn *Func) Type {
	if fn == nil || fn.Name != "next" || fn.Associated || fn.ConditionalReceiver ||
		fn.Receiver == nil || fn.Receiver.Mode != "&" ||
		len(fn.Params) != 0 || len(fn.TypeParams) != 0 {
		return nil
	}
	if ret, ok := fn.Ret.(*Tuple); ok && len(ret.Elems) == 2 && ret.Elems[1] == Bool {
		return ret.Elems[0]
	}
	return nil
}
