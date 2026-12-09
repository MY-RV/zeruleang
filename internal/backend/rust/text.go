package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
	"unicode/utf16"
)

func (e *emitter) textOwned(code string, t ir.Type) string {
	if _, ok := t.(*ir.TypeParam); ok {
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
	if t == ir.Utf16 {
		return "crate::" + e.textModule + "::Utf16((" + code + ").encode_utf16().collect())"
	}
	if t == ir.Utf32 {
		return "crate::" + e.textModule + "::Utf32((" + code + ").chars().collect())"
	}
	return "<" + e.rustType(t, false) + " as crate::" + e.textModule + "::Utf>::from_text(&(" + code + "))"
}
func (e *emitter) text8(x ir.Expr) string {
	if x.Type() == ir.String {
		return "(" + e.textView(x) + ").to_string()"
	}
	return "crate::" + e.textModule + "::Source::text(" + e.textView(x) + ")"
}
func (e *emitter) textView(x ir.Expr) string {
	if a := sharedBase(x); a != nil {
		if _, held := e.sharedHeld(a); held {
			return "&(" + e.readPlace(x) + ")"
		}
	}
	return e.expr(x, view)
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
	var units []string
	if x.Type() == ir.Utf16 {
		for _, u := range utf16.Encode([]rune(x.Value)) {
			units = append(units, fmt.Sprintf("%du16", u))
		}
	} else {
		for _, u := range x.Value {
			units = append(units, fmt.Sprintf("'\\u{%x}'", u))
		}
	}
	code := "[" + strings.Join(units, ", ") + "]"
	if c != owned {
		return "&" + code + "[..]"
	}
	return e.textOwned("&"+code, x.Type())
}
func (e *emitter) textSlice(x *ir.Slice, c ctx) string {
	lo, hi := "0usize", e.none
	if x.Lo != nil {
		lo = "(" + e.expr(x.Lo, natural) + ") as usize"
	}
	if x.Hi != nil {
		hi = e.some + "((" + e.expr(x.Hi, natural) + ") as usize)"
	}
	if _, ok := x.Type().(*ir.TypeParam); ok {
		code := "crate::" + e.textModule + "::Source::text_slice(" + e.textView(x.X) + ", " + lo + ", " + hi + ")"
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
	recv := func() string { return e.textView(x.X) }
	switch x.Name {
	case "convert":
		return e.valueAdapt(e.textBuild(e.text8(x.X), x.T), x.T, c)
	case "fromBytes":
		e.usesError = true
		code := "match ::std::string::String::from_utf8((" + recv() + ").to_vec()) { ::std::result::Result::Ok(v) => (" + e.some + "(v), " + e.none + "), ::std::result::Result::Err(err) => (" + e.none + ", " + e.some + "(" + e.errorName() + " { msg: err.to_string() })) }"
		return "(" + code + ")"
	case "byte":
		return "(" + recv() + ").as_bytes()"
	case "toByte":
		return e.valueAdapt("("+recv()+").as_bytes().to_vec()", x.T, c)
	case "rune":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return "crate::" + e.textModule + "::Source::runes(" + recv() + ")"
		}
		suffix := "8"
		if x.X.Type() == ir.Utf16 {
			suffix = "16"
		}
		if x.X.Type() == ir.Utf32 {
			suffix = "32"
		}
		return "crate::" + e.textModule + "::Runes::from" + suffix + "(" + recv() + ")"
	case "toRune":
		return e.valueAdapt("("+e.text8(x.X)+").chars().collect::<"+e.vectorType+"<char>>()", x.T, c)
	case "len":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return "crate::" + e.textModule + "::Source::unit_len(" + recv() + ")"
		}
		return "(" + recv() + ").len()"
	case "trim", "trimStart", "trimEnd":
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			code := "crate::" + e.textModule + "::Source::text_trim(" + recv() + ", " + fmt.Sprint(x.Name != "trimEnd") + ", " + fmt.Sprint(x.Name != "trimStart") + ")"
			if c == owned {
				return e.textOwned(code, x.T)
			}
			return code
		}
		name := map[string]string{"trim": "trim", "trimStart": "trim_start", "trimEnd": "trim_end"}[x.Name]
		var code string
		if x.X.Type() == ir.String {
			code = "(" + recv() + ")." + name + "()"
		} else {
			suffix := "16"
			if x.X.Type() == ir.Utf32 {
				suffix = "32"
			}
			code = "crate::" + e.textModule + "::trim" + suffix + "(" + recv() + ", " + fmt.Sprint(x.Name != "trimEnd") + ", " + fmt.Sprint(x.Name != "trimStart") + ")"
		}
		if c == owned {
			return e.textOwned(code, x.T)
		}
		return code
	case "push", "pop", "popStart", "popAt", "clear", "reserve", "cap":
		return e.textMutation(x, c)
	}
	input := "(" + e.text8(x.X) + ")"
	args := []string{}
	for _, a := range x.Args {
		args = append(args, "&("+e.text8(a)+")")
	}
	name := map[string]string{"toUpper": "to_uppercase", "toLower": "to_lowercase", "startsWith": "starts_with", "endsWith": "ends_with", "isEmpty": "is_empty"}[x.Name]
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
	if x.Name == "find" {
		if _, ok := x.X.Type().(*ir.TypeParam); ok {
			return "crate::" + e.textModule + "::Source::text_find(" + recv() + ", " + args[0] + ")"
		}
	}
	if x.Name == "find" && x.X.Type() != ir.String {
		suffix := "16"
		if x.X.Type() == ir.Utf32 {
			suffix = "32"
		}
		code = "crate::" + e.textModule + "::find" + suffix + "(" + recv() + ", " + args[0] + ")"
	}
	if ir.IsText(x.T) {
		code = e.textBuild(code, x.T)
	}
	return e.valueAdapt(code, x.T, c)
}
func (e *emitter) textMutation(x *ir.StringCall, c ctx) string {
	indices, place := e.placeCode(x.X)
	if ref, ok := x.X.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" {
		place = "*(" + place + ")"
	}
	var b strings.Builder
	b.WriteString("{ " + indices)
	var args []string
	for _, a := range x.Args {
		n := e.temp()
		if cl, ok := a.(*ir.Clone); ok && cl.X.Type().Kind() == ir.KArray {
			elem := cl.X.Type().(*ir.Array).Elem
			input := e.expr(cl.X, view)
			decode := "v.to_string()"
			if elem != ir.String {
				decode = "crate::" + e.textModule + "::Source::text(v)"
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
	if _, generic := x.X.Type().(*ir.TypeParam); generic {
		if x.Name == "push" {
			for _, a := range args {
				if strings.HasPrefix(a, "...") {
					v := e.temp()
					b.WriteString("for " + v + " in " + a[3:] + " { crate::" + e.textModule + "::Utf::text_push(" + recv + ", &" + v + "); } ")
				} else {
					b.WriteString("crate::" + e.textModule + "::Utf::text_push(" + recv + ", &" + a + "); ")
				}
			}
		} else {
			name := map[string]string{"pop": "text_pop", "popStart": "text_pop_start", "popAt": "text_pop_at", "cap": "text_cap", "clear": "text_clear", "reserve": "text_reserve"}[x.Name]
			b.WriteString("crate::" + e.textModule + "::Utf::" + name + "(" + strings.Join(append([]string{recv}, args...), ", ") + ")")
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
	case "pop", "popStart":
		b.WriteString("crate::" + e.textModule + "::" + x.Name + suffix + "(" + recv + ")")
	case "popAt":
		b.WriteString("crate::" + e.textModule + "::popAt" + suffix + "(" + recv + ", " + args[0] + ")")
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
	e.sb.WriteString(textRuntime)
	e.line("}")
}

const textRuntime = `
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<u16>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<char>);
    impl std::ops::Deref for Utf16 { type Target = [u16]; fn deref(&self) -> &[u16] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [char]; fn deref(&self) -> &[char] { &self.0 } }
    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn units(&self) -> &[Self::Unit];
        fn unit_len(&self)->usize {self.units().len()}
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
        fn text_find(&self,needle:&str)->Option<usize>;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn units(&self)->&[Self::Unit] {(self).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self).find(needle)}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn units(&self)->&[Self::Unit] {(self.as_str()).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self.as_str()).find(needle)}
    }
    impl Source for [u16] {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {String::from_utf16(self).expect("invalid UTF-16")}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self,needle)}
    }
    impl Source for [char] {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.iter().collect()}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self,needle)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self.0.as_slice(),needle)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self.0.as_slice(),needle)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_pop_start(&mut self)->Option<char>;
        fn text_pop_at(&mut self,i:usize)->char;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart8(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt8(self,i)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart16(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt16(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart32(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt32(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[u16],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&s[i])) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[u16],lo:usize,hi:Option<usize>)->&[u16] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[char],lo:usize,hi:Option<usize>)->&[char] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[u16],start:bool,end:bool)->&[u16] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[char],start:bool,end:bool)->&[char] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&s[lo].is_whitespace(){lo+=1}}if end{while hi>lo&&s[hi-1].is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn find16(s:&[u16],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].encode_utf16().count())}
    pub(crate) fn find32(s:&[char],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].chars().count())}
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16())}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars())}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=std::char::decode_utf16(s.0.iter().copied()).last()?.expect("invalid UTF-16");s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop()}
    pub(crate) fn popStart8(s:&mut String)->Option<char>{if s.is_empty(){None}else{Some(s.remove(0))}}
    pub(crate) fn popStart16(s:&mut Utf16)->Option<char>{if s.0.is_empty(){None}else{Some(popAt16(s,0))}}
    pub(crate) fn popStart32(s:&mut Utf32)->Option<char>{if s.0.is_empty(){None}else{Some(s.0.remove(0))}}
    pub(crate) fn popAt8(s:&mut String,i:usize)->char{s.remove(i)}
    pub(crate) fn popAt16(s:&mut Utf16,i:usize)->char{assert!(i<s.len()&&boundary16(s,i),"character boundary");let c=std::char::decode_utf16(s.0[i..].iter().copied()).next().unwrap().expect("invalid UTF-16");s.0.drain(i..i+c.len_utf16());c}
    pub(crate) fn popAt32(s:&mut Utf32,i:usize)->char{s.0.remove(i)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=v}
    #[derive(Clone)]
    pub(crate) enum Runes<'a>{U8(std::str::Chars<'a>),U16(std::char::DecodeUtf16<std::iter::Copied<std::slice::Iter<'a,u16>>>),U32(std::iter::Copied<std::slice::Iter<'a,char>>)}
    impl<'a> Runes<'a>{pub(crate) fn from8(s:&'a str)->Self{Self::U8(s.chars())}pub(crate) fn from16(s:&'a [u16])->Self{Self::U16(std::char::decode_utf16(s.iter().copied()))}pub(crate) fn from32(s:&'a [char])->Self{Self::U32(s.iter().copied())}}
    impl Iterator for Runes<'_>{type Item=char;fn next(&mut self)->Option<char>{match self{Self::U8(i)=>i.next(),Self::U16(i)=>i.next().map(|c|c.expect("invalid UTF-16")),Self::U32(i)=>i.next()}}}
`
