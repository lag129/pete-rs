pub(super) fn calc(s: &str) -> Result<f64, &'static str> {
    let normalized = normalize(s);
    let value = calc_parser::calc(&normalized).map_err(|_| "Invalid expression")?;

    if value.is_finite() {
        Ok(value)
    } else {
        Err("Result is not finite")
    }
}

fn normalize(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

peg::parser! {
    grammar calc_parser() for str {
        pub rule calc() -> f64
            = precedence! {
                l:(@) "+" r:@ { l + r }
                l:(@) "-" r:@ { l - r }
                --
                l:(@) "*" r:@ { l * r }
                l:(@) "/" r:@ { l / r }
                l:(@) "%" r:@ { l % r }
                --
                "-" v:@ { -v }
                n:number() { n }
                "(" c:calc() ")" { c }
        }

        rule number() -> f64
            = n:$(['0'..='9']+ ("." ['0'..='9']*)?) { n.parse().unwrap() }
    }
}
