// Homework 6 — Lambda calculus interpreter
// Anotidaishe Chipanga
//
// Grammar:
//   <term> ::= <name> | "\" <name> "." <term> | "(" <term> " " <term> ")"

use std::collections::HashSet;
use std::fmt;

// ---------------------------------------------------------------------------
// Subtask 1 — the Term type, helpers and Display (1 pt)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Term {
    /// a variable: x
    Var(String),
    /// a function: \param.body
    Lam(String, Box<Term>),
    /// an application: (f arg)
    App(Box<Term>, Box<Term>),
}

use Term::{App, Lam, Var};

fn var(name: &str) -> Term {
    Var(name.to_string())
}

fn lam(param: &str, body: Term) -> Term {
    Lam(param.to_string(), Box::new(body))
}

fn app(f: Term, arg: Term) -> Term {
    App(Box::new(f), Box::new(arg))
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Var(name) => write!(f, "{name}"),
            Lam(param, body) => write!(f, "\\{param}.{body}"),
            App(func, arg) => write!(f, "({func} {arg})"),
        }
    }
}

impl Term {
    // -----------------------------------------------------------------------
    // Subtask 2 — free variables (1 pt)
    // -----------------------------------------------------------------------

    /// Variables that are used but not bound by an enclosing `\`.
    fn free_vars(&self) -> HashSet<String> {
        match self {
            Var(name) => HashSet::from([name.clone()]),
            Lam(param, body) => {
                let mut vars = body.free_vars();
                vars.remove(param); // the parameter is bound inside
                vars
            }
            App(func, arg) => {
                let mut vars = func.free_vars();
                vars.extend(arg.free_vars());
                vars
            }
        }
    }

    // -----------------------------------------------------------------------
    // Subtask 3 — substitution (1 pt)
    // -----------------------------------------------------------------------

    /// Replaces every FREE occurrence of `name` by `value`.
    /// (We assume `value` has no free variables that are bound inside self,
    /// so no renaming is needed.)
    fn substitute(&self, name: &str, value: &Term) -> Term {
        match self {
            Var(n) if n == name => value.clone(),
            Var(_) => self.clone(),
            // Inside \name.… the name refers to the parameter, not the free
            // variable, so we stop here.
            Lam(param, _) if param == name => self.clone(),
            Lam(param, body) => Lam(param.clone(), Box::new(body.substitute(name, value))),
            App(func, arg) => app(func.substitute(name, value), arg.substitute(name, value)),
        }
    }

    // -----------------------------------------------------------------------
    // Subtask 4 — one β-reduction step, leftmost-outermost (1.5 pt)
    // -----------------------------------------------------------------------

    fn step(&self) -> Option<Term> {
        match self {
            Var(_) => None,
            // reduce inside function bodies
            Lam(param, body) => body.step().map(|b| Lam(param.clone(), Box::new(b))),
            App(func, arg) => {
                // outermost first: if the left side is a function, this
                // application itself is the redex  (\x.t u) -> t[x := u]
                if let Lam(param, body) = func.as_ref() {
                    return Some(body.substitute(param, arg));
                }
                // otherwise leftmost first: try a step in t, then in u
                if let Some(f2) = func.step() {
                    return Some(App(Box::new(f2), arg.clone()));
                }
                arg.step().map(|a2| App(func.clone(), Box::new(a2)))
            }
        }
    }

    // -----------------------------------------------------------------------
    // Subtask 5 — normalize (0.5 pt)
    // -----------------------------------------------------------------------

    /// Applies `step` until no step is left and returns the normal form,
    /// or None if the term is still not normal after `limit` steps.
    //
    // What happens with Ω = (\x.(x x) \x.(x x)):
    // The only redex is the whole term. Substituting \x.(x x) for x in
    // (x x) gives (\x.(x x) \x.(x x)) — exactly Ω again. So every step turns
    // Ω into itself, there is never a point where no step is left, and the
    // reduction would loop forever. Ω has no normal form; that is why we need
    // the `limit`, and normalize(100) returns None for it.
    fn normalize(&self, limit: usize) -> Option<Term> {
        let mut term = self.clone();
        for _ in 0..limit {
            match term.step() {
                Some(next) => term = next,
                None => return Some(term),
            }
        }
        // used up all steps: fine only if we happen to be in normal form now
        if term.step().is_none() { Some(term) } else { None }
    }
}

// ---------------------------------------------------------------------------

fn main() {
    let k = lam("x", lam("y", var("x")));
    let omega_half = lam("x", app(var("x"), var("x")));
    let omega = app(omega_half.clone(), omega_half);

    let example = lam("x", app(var("x"), var("y")));
    println!("{example}  free vars: {:?}", example.free_vars());
    println!("K = {k}");
    println!("Ω = {omega}");
    println!("((K a) b) normalizes to {}", app(app(k, var("a")), var("b")).normalize(100).unwrap());
    println!("Ω normalize(100) = {:?}", omega.normalize(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k() -> Term {
        lam("x", lam("y", var("x")))
    }

    fn omega() -> Term {
        let half = lam("x", app(var("x"), var("x")));
        app(half.clone(), half)
    }

    /// Church numeral 2 = \f.\x.(f (f x))
    fn two() -> Term {
        lam("f", lam("x", app(var("f"), app(var("f"), var("x")))))
    }

    fn set(items: &[&str]) -> HashSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn display() {
        assert_eq!(lam("x", app(var("x"), var("y"))).to_string(), "\\x.(x y)");
        assert_eq!(k().to_string(), "\\x.\\y.x");
        assert_eq!(omega().to_string(), "(\\x.(x x) \\x.(x x))");
    }

    #[test]
    fn free_vars() {
        assert_eq!(lam("x", app(var("x"), var("y"))).free_vars(), set(&["y"]));
        assert_eq!(app(lam("x", var("x")), var("x")).free_vars(), set(&["x"]));
        assert_eq!(lam("x", lam("y", var("x"))).free_vars(), set(&[]));
    }

    #[test]
    fn substitute() {
        // (x \x.x) with x := z  gives  (z \x.x)
        let t = app(var("x"), lam("x", var("x")));
        assert_eq!(t.substitute("x", &var("z")).to_string(), "(z \\x.x)");
    }

    #[test]
    fn identity() {
        let t = app(lam("x", var("x")), var("y"));
        assert_eq!(t.step(), Some(var("y")));
        assert_eq!(t.normalize(100), Some(var("y")));
    }

    #[test]
    fn k_a_b() {
        let t = app(app(k(), var("a")), var("b"));
        assert_eq!(t.step(), Some(app(lam("y", var("a")), var("b"))));
        assert_eq!(t.normalize(100), Some(var("a")));
    }

    #[test]
    fn k_id_omega() {
        // must not get stuck on Ω because we reduce outermost first
        let id = lam("x", var("x"));
        let t = app(app(k(), id.clone()), omega());
        assert_eq!(t.step(), Some(app(lam("y", id.clone()), omega())));
        assert_eq!(t.normalize(100), Some(id));
    }

    #[test]
    fn two_plus_one() {
        // \n.\f.\x.(f ((n f) x))
        let succ = lam("n", lam("f", lam("x",
            app(var("f"), app(app(var("n"), var("f")), var("x"))))));
        let t = app(succ, two());
        assert_eq!(t.normalize(100).unwrap().to_string(), "\\f.\\x.(f (f (f x)))");
    }

    #[test]
    fn two_plus_two() {
        // \m.\n.\f.\x.((m f) ((n f) x))
        let plus = lam("m", lam("n", lam("f", lam("x", app(
            app(var("m"), var("f")),
            app(app(var("n"), var("f")), var("x")),
        )))));
        let t = app(app(plus, two()), two());
        assert_eq!(t.normalize(100).unwrap().to_string(), "\\f.\\x.(f (f (f (f x))))");
    }

    #[test]
    fn omega_loops() {
        assert_eq!(omega().step(), Some(omega()));
        assert_eq!(omega().normalize(100), None);
    }

    #[test]
    fn normal_form_has_no_step() {
        assert_eq!(var("x").step(), None);
        assert_eq!(lam("x", var("x")).normalize(0), Some(lam("x", var("x"))));
    }
}
