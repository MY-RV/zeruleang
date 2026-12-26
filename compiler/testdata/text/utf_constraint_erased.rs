#![forbid(unsafe_code)]
// Generado por zer desde utf_constraint_erased.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod __zr_text {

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
    pub(crate) fn units<'a, S: SourceRef<'a> + 'a>(source: S) -> impl Iterator<Item=S::Unit> + 'a {
        (0..source.borrowed_unit_len()).map(move |i| source.borrowed_unit_at(i))
    }

    pub(crate) trait Source: ErasedSource {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View<'a>: SourceRef<'a, Unit=Self::Unit> where Self: 'a;
        fn text(&self) -> String;
        fn unit_at(&self, index: usize) -> Self::Unit;
        fn unit_len(&self) -> usize;
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_>;
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_>;
    }
    impl Source for str {
        type Unit=u8;type View<'a> = &'a str;
        fn text(&self)->String {self.to_string()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
    }
    impl Source for String {
        type Unit=u8;type View<'a> = &'a str;
        fn text(&self)->String {self.clone()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
    }
    impl Source for [[u8; 2]] {
        type Unit=u16;type View<'a> = &'a [[u8; 2]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {trim16(self,start,end)}
    }
    impl Source for [[u8; 4]] {
        type Unit=char;type View<'a> = &'a [[u8; 4]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> char { decode32(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {trim32(self,start,end)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View<'a> = &'a [[u8; 2]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {trim16(self.0.as_slice(),start,end)}
    }
    impl Source for Utf32 {
        type Unit=char;type View<'a> = &'a [[u8; 4]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> char { decode32(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->Self::View<'_> {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->Self::View<'_> {trim32(self.0.as_slice(),start,end)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn from_erased(s: UtfView<'_>) -> Self { Self::from_text(&s.text()) }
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

    #[derive(Clone, Debug)]
    pub(crate) enum UtfValue { U8(String), U16(Utf16), U32(Utf32) }

    #[derive(Clone, Copy)]
    pub(crate) enum UtfView<'a> { U8(&'a str), U16(&'a [[u8; 2]]), U32(&'a [[u8; 4]]) }

    impl UtfValue {
        pub(crate) fn as_utf(&self) -> UtfView<'_> {
            match self {
                Self::U8(s) => UtfView::U8(s),
                Self::U16(s) => UtfView::U16(s),
                Self::U32(s) => UtfView::U32(s),
            }
        }
    }

    impl<'a> UtfView<'a> {
        pub(crate) fn to_owned(self) -> UtfValue {
            match self {
                Self::U8(s) => UtfValue::U8(s.to_owned()),
                Self::U16(s) => UtfValue::U16(Utf16(s.to_vec())),
                Self::U32(s) => UtfValue::U32(Utf32(s.to_vec())),
            }
        }
        pub(crate) fn text(self) -> String {
            match self {
                Self::U8(s) => s.text(),
                Self::U16(s) => s.text(),
                Self::U32(s) => s.text(),
            }
        }
        pub(crate) fn runes(self) -> Runes<'a> {
            match self {
                Self::U8(s) => s.runes(),
                Self::U16(s) => s.runes(),
                Self::U32(s) => s.runes(),
            }
        }
        pub(crate) fn trim(self) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.trim()),
                Self::U16(s) => Self::U16(s.text_trim(true, true)),
                Self::U32(s) => Self::U32(s.text_trim(true, true)),
            }
        }
        fn build(self, text: String) -> UtfValue {
            match self {
                Self::U8(_) => UtfValue::U8(text),
                Self::U16(_) => UtfValue::U16(Utf16::from_text(&text)),
                Self::U32(_) => UtfValue::U32(Utf32::from_text(&text)),
            }
        }
        pub(crate) fn map_text(self, f: impl FnOnce(String) -> String) -> UtfValue {
            self.build(f(self.text()))
        }
        pub(crate) fn split(self, sep: &str) -> Vec<UtfValue> {
            self.text().split(sep).map(|part| self.build(part.to_owned())).collect()
        }
    }

    pub(crate) trait ErasedSource {
        fn erased_utf(&self) -> UtfView<'_>;
    }
    impl ErasedSource for str {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for String {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for [[u8; 2]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for Utf16 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for [[u8; 4]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }
    impl ErasedSource for Utf32 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }

    impl ErasedSource for UtfValue {
        fn erased_utf(&self) -> UtfView<'_> { self.as_utf() }
    }

    pub(crate) trait ErasedMut: ErasedSource {
        fn text_push(&mut self, s: &str);
        fn text_pop(&mut self) -> Option<char>;
        fn text_clear(&mut self);
        fn text_reserve(&mut self, n: usize);
        fn take_value(&mut self) -> UtfValue;
        fn replace_value(&mut self, value: UtfValue);
    }

    macro_rules! mut_text {
        ($($ty:ty => $variant:ident),*) => {$(
            impl ErasedMut for $ty {
                fn text_push(&mut self, s: &str) { Utf::text_push(self, s) }
                fn text_pop(&mut self) -> Option<char> { Utf::text_pop(self) }
                fn text_clear(&mut self) { Utf::text_clear(self) }
                fn text_reserve(&mut self, n: usize) { Utf::text_reserve(self, n) }
                fn take_value(&mut self) -> UtfValue {
                    UtfValue::$variant(std::mem::replace(self, Self::from_text("")))
                }
                fn replace_value(&mut self, value: UtfValue) {
                    *self = match value {
                        UtfValue::$variant(text) => text,
                        other => Self::from_text(&other.as_utf().text()),
                    };
                }
            }
        )*};
    }
    mut_text!(String => U8, Utf16 => U16, Utf32 => U32);

    impl UtfValue {
        fn as_erased_mut(&mut self) -> &mut dyn ErasedMut {
            match self {
                Self::U8(s) => s,
                Self::U16(s) => s,
                Self::U32(s) => s,
            }
        }
    }
    impl ErasedMut for UtfValue {
        fn text_push(&mut self, s: &str) { self.as_erased_mut().text_push(s) }
        fn text_pop(&mut self) -> Option<char> { self.as_erased_mut().text_pop() }
        fn text_clear(&mut self) { self.as_erased_mut().text_clear() }
        fn text_reserve(&mut self, n: usize) { self.as_erased_mut().text_reserve(n) }
        fn take_value(&mut self) -> UtfValue {
            std::mem::replace(self, UtfValue::U8(String::new()))
        }
        fn replace_value(&mut self, value: UtfValue) { *self = value; }
    }

    // Move the buffer into the generic parameter's sized storage for the
    // duration of the exclusive call. Restore it even if the call fails.
    pub(crate) struct UtfWriteback<'a> {
        target: &'a mut dyn ErasedMut,
        pub(crate) value: UtfValue,
    }
    impl<'a> UtfWriteback<'a> {
        pub(crate) fn new(target: &'a mut dyn ErasedMut) -> Self {
            let value = target.take_value();
            Self { target, value }
        }
    }
    impl Drop for UtfWriteback<'_> {
        fn drop(&mut self) {
            let value = std::mem::replace(&mut self.value, UtfValue::U8(String::new()));
            self.target.replace_value(value);
        }
    }

    pub(crate) trait SourceRef<'a>: Copy {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: SourceRef<'a, Unit=Self::Unit>;
        fn borrowed_text(self) -> String;
        fn borrowed_unit_at(self, index: usize) -> Self::Unit;
        fn borrowed_unit_len(self) -> usize;
        fn borrowed_runes(self) -> Runes<'a>;
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self::View;
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self::View;
        fn borrowed_utf(self) -> UtfView<'a>;
    }
    impl<'a, S: Source + ?Sized> SourceRef<'a> for &'a S {
        type Unit = S::Unit;
        type View = S::View<'a>;
        fn borrowed_text(self) -> String { self.text() }
        fn borrowed_unit_at(self, index: usize) -> Self::Unit { self.unit_at(index) }
        fn borrowed_unit_len(self) -> usize { self.unit_len() }
        fn borrowed_runes(self) -> Runes<'a> { self.runes() }
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self::View { self.text_slice(lo, hi) }
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self::View { self.text_trim(start, end) }
        fn borrowed_utf(self) -> UtfView<'a> { self.erased_utf() }
    }

    #[derive(Clone, Copy, PartialEq)]
    pub(crate) enum UtfUnit { U8(u8), U16(u16), U32(char) }
    impl std::fmt::Display for UtfUnit {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Self::U8(unit) => std::fmt::Display::fmt(unit, f),
                Self::U16(unit) => std::fmt::Display::fmt(unit, f),
                Self::U32(unit) => std::fmt::Display::fmt(unit, f),
            }
        }
    }

    impl<'a> SourceRef<'a> for UtfView<'a> {
        type Unit = UtfUnit;
        type View = Self;
        fn borrowed_text(self) -> String { self.text() }
        fn borrowed_unit_at(self, index: usize) -> Self::Unit {
            match self {
                Self::U8(s) => UtfUnit::U8(s.unit_at(index)),
                Self::U16(s) => UtfUnit::U16(s.unit_at(index)),
                Self::U32(s) => UtfUnit::U32(s.unit_at(index)),
            }
        }
        fn borrowed_unit_len(self) -> usize {
            match self {
                Self::U8(s) => s.len(),
                Self::U16(s) => s.len(),
                Self::U32(s) => s.len(),
            }
        }
        fn borrowed_runes(self) -> Runes<'a> { self.runes() }
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.text_slice(lo, hi)),
                Self::U16(s) => Self::U16(s.text_slice(lo, hi)),
                Self::U32(s) => Self::U32(s.text_slice(lo, hi)),
            }
        }
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.text_trim(start, end)),
                Self::U16(s) => Self::U16(s.text_trim(start, end)),
                Self::U32(s) => Self::U32(s.text_trim(start, end)),
            }
        }
        fn borrowed_utf(self) -> Self { self }
    }
    impl UtfView<'_> {
        pub(crate) fn address(self, index: Option<usize>) -> *const () {
            match (self, index) {
                (Self::U8(s), None) => s.as_ptr().cast(),
                (Self::U16(s), None) => s.as_ptr().cast(),
                (Self::U32(s), None) => s.as_ptr().cast(),
                (Self::U8(s), Some(i)) => std::ptr::from_ref(&s.as_bytes()[i]).cast(),
                (Self::U16(s), Some(i)) => std::ptr::from_ref(&s[i]).cast(),
                (Self::U32(s), Some(i)) => std::ptr::from_ref(&s[i]).cast(),
            }
        }
    }
    impl Source for UtfValue {
        type Unit = UtfUnit;
        type View<'a> = UtfView<'a>;
        fn text(&self) -> String { self.as_utf().text() }
        fn unit_at(&self, index: usize) -> Self::Unit { self.as_utf().borrowed_unit_at(index) }
        fn unit_len(&self) -> usize { self.as_utf().borrowed_unit_len() }
        fn runes(&self) -> Runes<'_> { self.as_utf().runes() }
        fn text_slice(&self, lo: usize, hi: Option<usize>) -> UtfView<'_> {
            self.as_utf().borrowed_text_slice(lo, hi)
        }
        fn text_trim(&self, start: bool, end: bool) -> UtfView<'_> {
            self.as_utf().borrowed_text_trim(start, end)
        }
    }
    impl Utf for UtfValue {
        fn from_text(s: &str) -> Self { Self::U8(s.to_owned()) }
        fn from_erased(s: UtfView<'_>) -> Self { s.to_owned() }
        fn text_push(&mut self, suffix: &str) {
            match self {
                Self::U8(s) => Utf::text_push(s, suffix),
                Self::U16(s) => Utf::text_push(s, suffix),
                Self::U32(s) => Utf::text_push(s, suffix),
            }
        }
        fn text_pop(&mut self) -> Option<char> {
            match self {
                Self::U8(s) => Utf::text_pop(s),
                Self::U16(s) => Utf::text_pop(s),
                Self::U32(s) => Utf::text_pop(s),
            }
        }
        fn text_cap(&self) -> usize {
            match self {
                Self::U8(s) => Utf::text_cap(s),
                Self::U16(s) => Utf::text_cap(s),
                Self::U32(s) => Utf::text_cap(s),
            }
        }
        fn text_clear(&mut self) {
            match self {
                Self::U8(s) => Utf::text_clear(s),
                Self::U16(s) => Utf::text_clear(s),
                Self::U32(s) => Utf::text_clear(s),
            }
        }
        fn text_reserve(&mut self, n: usize) {
            match self {
                Self::U8(s) => Utf::text_reserve(s, n),
                Self::U16(s) => Utf::text_reserve(s, n),
                Self::U32(s) => Utf::text_reserve(s, n),
            }
        }
        fn text_set(&mut self, i: usize, v: UtfUnit) {
            match (self, v) {
                (Self::U8(s), UtfUnit::U8(v)) => Utf::text_set(s, i, v),
                (Self::U16(s), UtfUnit::U16(v)) => Utf::text_set(s, i, v),
                (Self::U32(s), UtfUnit::U32(v)) => Utf::text_set(s, i, v),
                _ => panic!("la unidad no corresponde a la codificación del texto"),
            }
        }
    }
}

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

fn count<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &T) -> usize {
    return crate::__zr_text::SourceRef::borrowed_unit_len(s);
}

fn trimmed<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &'zr T) -> <T as crate::__zr_text::Source>::View<'zr> {
    return crate::__zr_text::SourceRef::borrowed_text_trim(s, true, true);
}

fn allUnits<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &'zr T) -> <T as crate::__zr_text::Source>::View<'zr> {
    return crate::__zr_text::SourceRef::borrowed_text_slice(s, (0) as usize, Some((crate::__zr_text::SourceRef::borrowed_unit_len(s)) as usize));
}

fn upper<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &T) -> T {
    return <T as crate::__zr_text::Utf>::from_erased((crate::__zr_text::SourceRef::borrowed_utf(s).map_text(|s| s.to_uppercase())).as_utf());
}

fn first<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &T) {
    println!("{}", crate::__zr_text::SourceRef::borrowed_unit_at(s, (0) as usize));
}

fn grow<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf + crate::__zr_text::ErasedMut>(s: &mut T) {
    { let __zr_tmp_0 = 32usize; let __zr_tmp_1 = &mut (*(s)); crate::__zr_text::Utf::text_reserve(__zr_tmp_1, __zr_tmp_0) };
    { let __zr_tmp_2 = crate::__zr_text::SourceRef::borrowed_text(&(<T as crate::__zr_text::Utf>::from_text(&("!".to_string())))); let __zr_tmp_3 = &mut (*(s)); crate::__zr_text::Utf::text_push(__zr_tmp_3, &__zr_tmp_2);  };
    println!("{}", crate::__zr_text::SourceRef::borrowed_unit_len(&*(s)));
}

fn growBorrowed(s: &mut dyn crate::__zr_text::ErasedMut) {
    grow::<crate::__zr_text::UtfValue>(&mut crate::__zr_text::UtfWriteback::new(&mut *s).value);
}

fn forward(s: crate::__zr_text::UtfView<'_>) {
    println!("{}", count::<crate::__zr_text::UtfValue>(&((s).to_owned())));
    println!("{}", (trimmed::<crate::__zr_text::UtfValue>(&((s).to_owned()))).text());
    println!("[{}]", (allUnits::<crate::__zr_text::UtfValue>(&((s).to_owned()))).text());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut w: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 32u16.to_ne_bytes() }, const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }, const { 32u16.to_ne_bytes() }]).to_vec());
    let mut s: crate::__zr_text::UtfValue = (crate::__zr_text::UtfView::U16(&w[..])).to_owned();
    println!("{}", count::<crate::__zr_text::UtfValue>(&(s)));
    first::<crate::__zr_text::UtfValue>(&(s));
    forward((s).as_utf());
    grow::<crate::__zr_text::UtfValue>(&mut (s));
    println!("{}", ((s).as_utf()).text());
    println!("{}", ((upper::<crate::__zr_text::UtfValue>(&(s))).as_utf()).text());
    println!("{}", count::<crate::__zr_text::UtfValue>(&(((upper::<crate::__zr_text::UtfValue>(&(s))).as_utf()).to_owned())));
    growBorrowed(&mut w);
    println!("{} {}", crate::__zr_text::SourceRef::borrowed_text(&w[..]), { let __zr_tmp_4 = &(w); __zr_tmp_4.0.capacity() } >= 32usize);
}
