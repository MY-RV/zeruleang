package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

func (e *emitter) timeCall(x *ir.TimeCall) string {
	if x.X != nil {
		receiver := "(" + e.expr(x.X, natural) + ")"
		if x.Name == "elapsed" {
			return "crate::" + e.durationType + "(" + receiver + ".elapsed())"
		}
		return receiver + ".millis()"
	}
	if x.T == ir.Instant {
		return "::std::time::Instant::now()"
	}
	arg := e.expr(x.Args[0], owned)
	switch x.Name {
	case "millis":
		return "crate::" + e.durationType + "(::std::time::Duration::from_millis(" + arg + "))"
	case "seconds":
		return "crate::" + e.durationType + "(::std::time::Duration::from_secs(" + arg + "))"
	default:
		return "crate::" + e.durationType + "(::std::time::Duration::from_secs((" + arg + ").checked_mul(60).expect(\"duración fuera de rango\")))"
	}
}
func (e *emitter) timeSupport() {
	code := strings.ReplaceAll(timeSupport, "$DURATION", e.durationType)
	for _, line := range strings.Split(strings.TrimSpace(code), "\n") {
		e.line("%s", line)
	}
}

const timeSupport = `
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct $DURATION(pub(crate) ::std::time::Duration);
impl $DURATION {
    pub(crate) fn millis(&self) -> u64 { self.0.as_millis().try_into().expect("duración fuera de rango") }
}
impl ::std::fmt::Display for $DURATION {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}ms", self.0.as_millis()) }
}
`
