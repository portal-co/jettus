#![no_std]

use core::fmt::Display;
pub fn jettus<'a>(text: &'a (dyn Display + 'a), func: &'a (dyn Display + 'a)) -> impl Display + 'a {
    Jettus { text, func }
}
struct Jettus<'a> {
    text: &'a (dyn Display + 'a),
    func: &'a (dyn Display + 'a),
}
impl<'a> Display for Jettus<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}(function(){{
{}
}}).toString().slice(12, -2))",
            self.func, self.text
        )
    }
}
