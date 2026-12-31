package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"strings"
	"unicode/utf16"
)

func (e *emitter) textOwned(code string, t ir.Type) string {
	if t == ir.UTF {
		return "(" + code + ").to_owned()"
	}
	if _, ok := t.(*ir.TypeParam); ok {
		if e.usesGenericUTF {
			return "<" + ident(t.String()) + " as crate::" + e.textModule + "::Utf>::from_erased(crate::" + e.textModule + "::SourceRef::borrowed_utf(" + code + "))"
		}
		return "<" + ident(t.String()) + " as crate::" + e.textModule + "::Utf>::from_text(&crate::" + e.textModule + "::Source::text(" + code + "))"
	}
	if t == ir.Utf16 {
		return "crate::" + e.textModule + "::Utf16((" + code + ").to_vec())"
	}
	if t == ir.Utf32 {
		return "crate::" + e.textModule + "::Utf32((" + code + ").to_vec())"
	}
	return "(" + code + ").to_owned()"
}
func (e *emitter) textBuild(code string, t ir.Type) string {
	if t == ir.String {
		return code
	}
	return "<" + e.rustType(t, false) + " as crate::" + e.textModule + "::Utf>::from_text(&(" + code + "))"
}
func (e *emitter) text8(x ir.Expr) string {
	if x.Type() == ir.UTF {
		return "(" + e.utfView(x) + ").text()"
	}
	if x.Type() == ir.String {
		return "(" + e.textView(x) + ").to_string()"
	}
	return e.textSourceMethod("text") + "(" + e.textView(x) + ")"
}
func (e *emitter) textView(x ir.Expr) string {
	if x.Type() == ir.UTF {
		return e.utfView(x)
	}
	code := e.expr(x, view)
	if e.usesGenericUTF && mutableTextReference(x) {
		return "&*(" + code + ")"
	}
	return code
}
func (e *emitter) textLiteral(x *ir.Str, c ctx) string {
	if _, ok := x.Type().(*ir.TypeParam); ok {
		return e.valueAdapt(e.textBuild(quote(x.Value)+".to_string()", x.Type()), x.Type(), c)
	}
	if x.Type() == ir.String {
		if c == owned {
			return e.stringType + "::from(" + quote(x.Value) + ")"
		}
		return quote(x.Value)
	}
	if x.Value == "" && c != owned {
		return "(&[] as &" + wideTextUnits(x.Type()) + ")"
	}
	code := wideTextLiteral(x.Value, x.Type())
	if c != owned {
		return "&" + code + "[..]"
	}
	return e.textOwned("&"+code, x.Type())
}

func wideTextLiteral(s string, t ir.Type) string {
	var units []string
	if t == ir.Utf16 {
		for _, u := range utf16.Encode([]rune(s)) {
			units = append(units, fmt.Sprintf("const { %du16.to_ne_bytes() }", u))
		}
	} else {
		for _, r := range s {
			units = append(units, fmt.Sprintf("const { %du32.to_ne_bytes() }", r))
		}
	}
	return "[" + strings.Join(units, ", ") + "]"
}

func wideTextUnits(t ir.Type) string {
	if t == ir.Utf16 {
		return "[[u8; 2]]"
	}
	return "[[u8; 4]]"
}

func (e *emitter) textUnits(code string) string {
	return "crate::" + e.textModule + "::units(" + code + ")"
}

func (e *emitter) textUnitAt(code, index string, t ir.Type) string {
	if t == ir.String {
		return "(" + code + ").as_bytes()[" + index + "]"
	}
	return e.textSourceMethod("unit_at") + "(" + code + ", " + index + ")"
}
func (e *emitter) textSlice(x *ir.Slice, c ctx) string {
	lo, hi := "0usize", e.none
	if x.Lo != nil {
		lo = e.sliceBound(x.Lo, x.Incl, false)
	}
	if x.Hi != nil {
		hi = e.some + "(" + e.sliceBound(x.Hi, x.Incl, true) + ")"
	}
	if _, ok := x.Type().(*ir.TypeParam); ok {
		code := e.textSourceMethod("text_slice") + "(" + e.textView(x.X) + ", " + lo + ", " + hi + ")"
		if c == owned {
			return e.textOwned(code, x.Type())
		}
		return code
	}
	suffix := "8"
	if x.Type() == ir.Utf16 {
		suffix = "16"
	}
	if x.Type() == ir.Utf32 {
		suffix = "32"
	}
	code := "crate::" + e.textModule + "::slice" + suffix + "(" + e.textView(x.X) + ", " + lo + ", " + hi + ")"
	if c == owned {
		return e.textOwned(code, x.Type())
	}
	return code
}
func (e *emitter) textCall(x *ir.StringCall, c ctx) string {
	if x.X.Type() == ir.UTF && x.Name != "convert" {
		if utfMutation(x.Name) {
			return e.textMutation(x, c)
		}
		return e.utfCall(x, c)
	}
	if textDecodeCall(x.Name) {
		return e.decodeText(x, c)
	}
	if textUnitCall(x) {
		return e.textUnitCall(x, c)
	}
	recv := func() string { return e.textView(x.X) }
	switch x.Name {
	case "convert":
		return e.valueAdapt(e.textBuild(e.text8(x.X), x.T), x.T, c)
	case "bytes", "toBytes":
		code := "(" + recv() + ")"
		switch x.X.Type() {
		case ir.Utf16, ir.Utf32:
			code += ".as_flattened()"
		default:
			code += ".as_bytes()"
		}
		if x.Name == "toBytes" {
			return e.valueAdapt(code+".to_vec()", x.T, c)
		}
		return code
	case "runes":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return e.textSourceMethod("runes") + "(" + recv() + ")"
		}
		suffix := "8"
		if x.X.Type() == ir.Utf16 {
			suffix = "16"
		}
		if x.X.Type() == ir.Utf32 {
			suffix = "32"
		}
		return "crate::" + e.textModule + "::Runes::from" + suffix + "(" + recv() + ")"
	case "fromRunes":
		code := "(" + recv() + ").iter().collect::<" + e.stringType + ">()"
		return e.valueAdapt("::std::result::Result::<"+e.rustType(x.T.(*ir.Result).Elem, false)+", "+e.errorName()+">::Ok("+e.textBuild(code, x.T.(*ir.Result).Elem)+")", x.T, c)
	case "toRunes":
		runes := e.textSourceMethod("runes") + "(" + recv() + ")"
		return e.valueAdapt(runes+".collect::<"+e.vectorType+"<char>>()", x.T, c)
	case "isEmpty":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return "(" + e.textSourceMethod("unit_len") + "(" + recv() + ") == 0)"
		}
		return "(" + recv() + ").is_empty()"
	case "len":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return e.textSourceMethod("unit_len") + "(" + recv() + ")"
		}
		return "(" + recv() + ").len()"
	case "trim", "trimStart", "trimEnd":
		code := e.textSourceMethod("text_trim") + "(" + recv() + ", " + fmt.Sprint(x.Name != "trimEnd") + ", " + fmt.Sprint(x.Name != "trimStart") + ")"
		if c == owned {
			return e.textOwned(code, x.T)
		}
		return code
	case "push", "pop", "tryPop", "clear", "reserve", "cap":
		return e.textMutation(x, c)
	}
	if e.usesGenericUTF && x.X.Type().Kind() == ir.KTypeParam {
		switch x.Name {
		case "toUpper", "toLower", "replace", "split":
			return e.genericUTFTransform(x, c)
		}
	}
	var input string
	if x.X.Type() == ir.String {
		input = "(" + recv() + ")"
	} else {
		input = "(" + e.text8(x.X) + ")"
	}
	args := []string{}
	for _, a := range x.Args {
		args = append(args, "&("+e.text8(a)+")")
	}
	name := map[string]string{"toUpper": "to_uppercase", "toLower": "to_lowercase", "startsWith": "starts_with", "endsWith": "ends_with"}[x.Name]
	if name == "" {
		name = x.Name
	}
	if x.Name == "split" {
		code := input + ".split((" + args[0] + ").as_str()).map(|s| " + e.textBuild("s.to_string()", x.X.Type()) + ").collect::<" + e.vectorType + "<_>>()"
		return e.valueAdapt(code, x.T, c)
	}
	// Rust's Pattern accepts &str, not &String.
	for i := range args {
		args[i] = "(" + args[i] + ").as_str()"
	}
	code := input + "." + name + "(" + strings.Join(args, ", ") + ")"
	if ir.IsText(x.T) {
		code = e.textBuild(code, x.T)
	}
	return e.valueAdapt(code, x.T, c)
}
func (e *emitter) textMutation(x *ir.StringCall, c ctx) string {
	indices, place := e.collectionReceiverPlace(x.X, x.Name)
	var b strings.Builder
	b.WriteString("{ " + indices)
	var args []string
	for _, a := range x.Args {
		n := e.temp()
		if a.Type().Kind() == ir.KArray {
			elem := a.Type().(*ir.Array).Elem
			input := e.expr(a, view)
			decode := "v.to_string()"
			if elem != ir.String {
				decode = e.textSourceMethod("text") + "(v)"
			}
			if elem == ir.UTF {
				decode = "v.as_utf().text()"
			}
			b.WriteString("let " + n + " = (" + input + ").iter().map(|v: &" + e.rustType(elem, false) + "| " + decode + ").collect::<" + e.vectorType + "<" + e.stringType + ">>(); ")
			args = append(args, "..."+n)
		} else {
			code := e.expr(a, natural)
			if ir.IsText(a.Type()) {
				code = e.text8(a)
			}
			b.WriteString("let " + n + " = " + code + "; ")
			args = append(args, n)
		}
	}
	recv := e.temp()
	mut := "&mut "
	if x.Name == "cap" {
		mut = "&"
	}
	b.WriteString("let " + recv + " = " + mut + "(" + place + "); ")
	trait := "crate::" + e.textModule + "::Utf"
	if x.X.Type() == ir.UTF {
		trait = "crate::" + e.textModule + "::ErasedMut"
	}
	switch x.Name {
	case "pop", "tryPop":
		value := trait + "::text_pop(" + recv + ")"
		b.WriteString(e.popValue(value, x.Name, "empty text") + " }")
		return e.valueAdapt(b.String(), x.T, c)
	}
	if _, generic := x.X.Type().(*ir.TypeParam); generic || x.X.Type() == ir.UTF {
		if x.Name == "push" {
			for _, a := range args {
				if strings.HasPrefix(a, "...") {
					v := e.temp()
					b.WriteString("for " + v + " in " + a[3:] + " { " + trait + "::text_push(" + recv + ", &" + v + "); } ")
				} else {
					b.WriteString(trait + "::text_push(" + recv + ", &" + a + "); ")
				}
			}
		} else {
			name := map[string]string{"cap": "text_cap", "clear": "text_clear", "reserve": "text_reserve"}[x.Name]
			b.WriteString(trait + "::" + name + "(" + strings.Join(append([]string{recv}, args...), ", ") + ")")
		}
		b.WriteString(" }")
		return e.valueAdapt(b.String(), x.T, c)
	}
	suffix := "8"
	if x.X.Type() == ir.Utf16 {
		suffix = "16"
	}
	if x.X.Type() == ir.Utf32 {
		suffix = "32"
	}
	switch x.Name {
	case "push":
		for _, a := range args {
			if strings.HasPrefix(a, "...") {
				v := e.temp()
				b.WriteString("for " + v + " in " + a[3:] + " { crate::" + e.textModule + "::push" + suffix + "(" + recv + ", &" + v + "); } ")
			} else {
				b.WriteString("crate::" + e.textModule + "::push" + suffix + "(" + recv + ", &" + a + "); ")
			}
		}
	case "cap":
		if suffix == "8" {
			b.WriteString(recv + ".capacity()")
		} else {
			b.WriteString(recv + ".0.capacity()")
		}
	case "clear", "reserve":
		field := ""
		if suffix != "8" {
			field = ".0"
		}
		b.WriteString(recv + field + "." + x.Name + "(" + strings.Join(args, ", ") + ")")
	}
	b.WriteString(" }")
	return e.valueAdapt(b.String(), x.T, c)
}
func (e *emitter) textSupport() {
	e.line("")
	e.line("mod %s {", e.textModule)
	runtime := textRuntime
	if e.comparisons[ir.Utf16] || e.comparisons[ir.Utf32] {
		runtime = strings.ReplaceAll(runtime, "PartialOrd, Ord)]", "PartialOrd, Ord, Hash)]")
		runtime += "\n    impl std::borrow::Borrow<[[u8; 2]]> for Utf16 { fn borrow(&self) -> &[[u8; 2]] { &self.0 } }\n    impl std::borrow::Borrow<[[u8; 4]]> for Utf32 { fn borrow(&self) -> &[[u8; 4]] { &self.0 } }\n"
	}
	if e.usesGenericUTF {
		runtime = genericUTFRuntime(runtime)
	}
	if e.usesTasks {
		runtime = strings.Replace(runtime,
			"type Unit: Copy + std::fmt::Display + PartialEq;",
			"type Unit: Copy + std::fmt::Display + PartialEq + Send + Sync + 'static;", 1)
	}
	e.sb.WriteString(e.textPrintBounds(e.textTruthBounds(runtime)))
	if e.usesTextUnits || e.usesTextDecode {
		e.sb.WriteString(textScalarsRuntime)
	}
	if e.usesTextUnits {
		e.sb.WriteString(textUnitsRuntime)
	}
	if e.usesTextDecode {
		e.sb.WriteString(textDecodeRuntime)
	}
	if e.usesErasedUTF {
		e.sb.WriteString(erasedUTFRuntime)
	}
	if e.usesUTFMut || e.usesGenericUTF {
		e.sb.WriteString(erasedUTFOwnedSource)
	}
	if e.usesUTFMut {
		e.utfMutableSupport()
	}
	if e.usesGenericUTF {
		runtime := genericErasedUTFRuntime
		if e.usesTasks {
			runtime = strings.Replace(runtime,
				"type Unit: Copy + std::fmt::Display + PartialEq;",
				"type Unit: Copy + std::fmt::Display + PartialEq + Send + Sync + 'static;", 1)
		}
		e.sb.WriteString(e.textPrintBounds(e.textTruthBounds(runtime)))
	}
	e.line("}")
}

const textRuntime = `
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<[u8; 2]>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<[u8; 4]>);
    impl std::ops::Deref for Utf16 { type Target = [[u8; 2]]; fn deref(&self) -> &[[u8; 2]] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [[u8; 4]]; fn deref(&self) -> &[[u8; 4]] { &self.0 } }
    // Wide units are stored as native byte arrays so byte views borrow the same buffer.
    fn decode16(unit: &[u8; 2]) -> u16 { u16::from_ne_bytes(*unit) }
    fn decode32(unit: &[u8; 4]) -> char { char::from_u32(u32::from_ne_bytes(*unit)).expect("invalid UTF-32") }
    fn encode32(rune: char) -> [u8; 4] { (rune as u32).to_ne_bytes() }
    pub(crate) fn units<S: Source + ?Sized>(source: &S) -> impl Iterator<Item=S::Unit> + '_ {
        (0..source.unit_len()).map(move |i| source.unit_at(i))
    }

    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn unit_at(&self, index: usize) -> Self::Unit;
        fn unit_len(&self) -> usize;
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
    }
    impl Source for [[u8; 2]] {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
    }
    impl Source for [[u8; 4]] {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> char { decode32(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> char { decode32(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().map(u16::to_ne_bytes).collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().map(encode32).collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[[u8; 2]],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&decode16(&s[i]))) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[[u8; 2]],lo:usize,hi:Option<usize>)->&[[u8; 2]] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[[u8; 4]],lo:usize,hi:Option<usize>)->&[[u8; 4]] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[[u8; 2]],start:bool,end:bool)->&[[u8; 2]] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[[u8; 4]],start:bool,end:bool)->&[[u8; 4]] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&decode32(&s[lo]).is_whitespace(){lo+=1}}if end{while hi>lo&&decode32(&s[hi-1]).is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16().map(u16::to_ne_bytes))}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars().map(encode32))}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=s.runes().last()?;s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop().as_ref().map(decode32)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v.to_ne_bytes()}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=encode32(v)}
    type Unit16Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 2]>, fn(&[u8; 2]) -> u16>;
    type Rune32Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 4]>, fn(&[u8; 4]) -> char>;
    #[derive(Clone)]
    pub(crate) enum Runes<'a> {
        U8(std::str::Chars<'a>),
        U16(std::char::DecodeUtf16<Unit16Iter<'a>>),
        U32(Rune32Iter<'a>),
    }
    impl<'a> Runes<'a> {
        pub(crate) fn from8(s: &'a str) -> Self { Self::U8(s.chars()) }
        pub(crate) fn from16(s: &'a [[u8; 2]]) -> Self { Self::U16(std::char::decode_utf16(s.iter().map(decode16 as fn(&[u8; 2]) -> u16))) }
        pub(crate) fn from32(s: &'a [[u8; 4]]) -> Self { Self::U32(s.iter().map(decode32)) }
    }
    impl Iterator for Runes<'_> {
        type Item = char;
        fn next(&mut self) -> Option<char> {
            match self {
                Self::U8(iter) => iter.next(),
                Self::U16(iter) => iter.next().map(|c| c.expect("invalid UTF-16")),
                Self::U32(iter) => iter.next(),
            }
        }
    }
`

func (e *emitter) interp(x *ir.Interp, c ctx) string {
	f, args := e.format(x)
	code := "format!(" + strings.Join(append([]string{f}, args...), ", ") + ")"
	if x.Type() == ir.String {
		return adapt(code, c, true)
	}
	return e.valueAdapt(e.textBuild(code, x.Type()), x.Type(), c)
}

func (e *scanState) scanTextCall(x *ir.StringCall) {
	e.usesText = true
	e.usesUTFMut = e.usesUTFMut || x.X.Type() == ir.UTF && utfMutation(x.Name)
	if textDecodeCall(x.Name) {
		e.usesTextDecode = true
		e.usesError = true
	}
	e.usesTextUnits = e.usesTextUnits || textUnitCall(x)
	if x.Name == "pop" {
		e.usesRuntime = true
	}
	e.scanExpr(x.X)
	for _, a := range x.Args {
		e.scanExpr(a)
	}
}
