//! TeX math as Unicode text, as far as it goes: Greek letters, operators
//! and relations, super- and subscripts that exist in Unicode, `\frac{a}{b}`
//! as a/b, `\sqrt{x}` as √x, `\mathbb{R}` as ℝ, accents. What it can't turn
//! into text stays TeX. For inline math (an image can't wrap with a
//! sentence), and display math where images can't be shown.

/// Commands that are one character
fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        // Greek
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" => "ϵ",
        "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "vartheta" => "ϑ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "varpi" => "ϖ",
        "rho" => "ρ",
        "varrho" => "ϱ",
        "sigma" => "σ",
        "varsigma" => "ς",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" => "ϕ",
        "varphi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Upsilon" => "Υ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        // Operators
        "sum" => "∑",
        "prod" => "∏",
        "coprod" => "∐",
        "int" => "∫",
        "iint" => "∬",
        "oint" => "∮",
        "partial" => "∂",
        "nabla" => "∇",
        "infty" => "∞",
        "pm" => "±",
        "mp" => "∓",
        "times" => "×",
        "div" => "÷",
        "cdot" => "·",
        "ast" => "∗",
        "star" => "⋆",
        "circ" => "∘",
        "bullet" => "•",
        "oplus" => "⊕",
        "otimes" => "⊗",
        "cup" => "∪",
        "cap" => "∩",
        "setminus" => "∖",
        "wedge" | "land" => "∧",
        "vee" | "lor" => "∨",
        "neg" | "lnot" => "¬",
        "forall" => "∀",
        "exists" => "∃",
        "nexists" => "∄",
        "emptyset" | "varnothing" => "∅",
        "ldots" | "dots" => "…",
        "cdots" => "⋯",
        "vdots" => "⋮",
        "ddots" => "⋱",
        "prime" => "′",
        "ell" => "ℓ",
        "hbar" => "ℏ",
        "Re" => "ℜ",
        "Im" => "ℑ",
        "aleph" => "ℵ",
        "angle" => "∠",
        "degree" => "°",
        "top" => "⊤",
        "bot" => "⊥",
        "perp" => "⟂",
        "mid" => "∣",
        "parallel" => "∥",
        // Relations
        "leq" | "le" => "≤",
        "geq" | "ge" => "≥",
        "neq" | "ne" => "≠",
        "approx" => "≈",
        "sim" => "∼",
        "simeq" => "≃",
        "cong" => "≅",
        "equiv" => "≡",
        "propto" => "∝",
        "ll" => "≪",
        "gg" => "≫",
        "in" => "∈",
        "notin" => "∉",
        "ni" => "∋",
        "subset" => "⊂",
        "supset" => "⊃",
        "subseteq" => "⊆",
        "supseteq" => "⊇",
        "to" | "rightarrow" => "→",
        "leftarrow" | "gets" => "←",
        "leftrightarrow" => "↔",
        "Rightarrow" | "implies" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" | "iff" => "⇔",
        "mapsto" => "↦",
        "uparrow" => "↑",
        "downarrow" => "↓",
        // Delimiters
        "langle" => "⟨",
        "rangle" => "⟩",
        "lceil" => "⌈",
        "rceil" => "⌉",
        "lfloor" => "⌊",
        "rfloor" => "⌋",
        "lvert" | "rvert" | "vert" => "|",
        "lVert" | "rVert" | "Vert" => "‖",
        "{" => "{",
        "}" => "}",
        "%" => "%",
        "$" => "$",
        "&" => "&",
        "#" => "#",
        "_" => "_",
        // Spaces
        "," | ":" | ";" | ">" => "\u{2009}",
        "!" => "",
        "quad" => "\u{2003}",
        "qquad" => "\u{2003}\u{2003}",
        " " => " ",
        _ => return None,
    })
}

/// Functions written upright: `\log x` is "log x"
const FUNCTIONS: &[&str] = &[
    "log", "ln", "exp", "sin", "cos", "tan", "sec", "csc", "cot", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "lim", "max", "min", "sup", "inf", "arg", "det", "dim", "gcd", "deg", "ker", "Pr", "argmax", "argmin",
];

fn sup(c: char) -> Option<char> {
    let pairs = [
        ('0', '⁰'),
        ('1', '¹'),
        ('2', '²'),
        ('3', '³'),
        ('4', '⁴'),
        ('5', '⁵'),
        ('6', '⁶'),
        ('7', '⁷'),
        ('8', '⁸'),
        ('9', '⁹'),
        ('+', '⁺'),
        ('-', '⁻'),
        ('−', '⁻'),
        ('=', '⁼'),
        ('(', '⁽'),
        (')', '⁾'),
        ('n', 'ⁿ'),
        ('i', 'ⁱ'),
        ('a', 'ᵃ'),
        ('b', 'ᵇ'),
        ('c', 'ᶜ'),
        ('d', 'ᵈ'),
        ('e', 'ᵉ'),
        ('f', 'ᶠ'),
        ('g', 'ᵍ'),
        ('h', 'ʰ'),
        ('j', 'ʲ'),
        ('k', 'ᵏ'),
        ('l', 'ˡ'),
        ('m', 'ᵐ'),
        ('o', 'ᵒ'),
        ('p', 'ᵖ'),
        ('r', 'ʳ'),
        ('s', 'ˢ'),
        ('t', 'ᵗ'),
        ('u', 'ᵘ'),
        ('v', 'ᵛ'),
        ('w', 'ʷ'),
        ('x', 'ˣ'),
        ('y', 'ʸ'),
        ('z', 'ᶻ'),
        ('T', 'ᵀ'),
        ('′', '′'),
    ];
    pairs.iter().find(|(a, _)| *a == c).map(|(_, b)| *b)
}

fn sub(c: char) -> Option<char> {
    let from = "0123456789+-−=()aeoxhklmnpstijruv";
    let to = "₀₁₂₃₄₅₆₇₈₉₊₋₋₌₍₎ₐₑₒₓₕₖₗₘₙₚₛₜᵢⱼᵣᵤᵥ";
    let i = from.chars().position(|x| x == c)?;
    to.chars().nth(i)
}

fn blackboard(c: char) -> Option<char> {
    Some(match c {
        'R' => 'ℝ',
        'N' => 'ℕ',
        'Z' => 'ℤ',
        'Q' => 'ℚ',
        'C' => 'ℂ',
        'P' => 'ℙ',
        'E' => '𝔼',
        'H' => 'ℍ',
        '1' => '𝟙',
        _ => return None,
    })
}

fn calligraphic(c: char) -> Option<char> {
    let from = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let to = "𝒜ℬ𝒞𝒟ℰℱ𝒢ℋℐ𝒥𝒦ℒℳ𝒩𝒪𝒫𝒬ℛ𝒮𝒯𝒰𝒱𝒲𝒳𝒴𝒵";
    let i = from.chars().position(|x| x == c)?;
    to.chars().nth(i)
}

/// Combining accents
fn accent(name: &str) -> Option<char> {
    Some(match name {
        "hat" | "widehat" => '\u{302}',
        "bar" | "overline" => '\u{305}',
        "vec" => '\u{20d7}',
        "dot" => '\u{307}',
        "ddot" => '\u{308}',
        "tilde" | "widetilde" => '\u{303}',
        _ => return None,
    })
}

struct Parser<'a> {
    s: &'a [char],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(|c| c == ' ') {
            self.i += 1;
        }
    }

    /// A command's name after `\`
    fn name(&mut self) -> String {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            self.i += 1;
        }
        if self.i == start {
            // `\,` `\{`: one character
            if let Some(c) = self.peek() {
                self.i += 1;
                return c.to_string();
            }
        }
        self.s[start..self.i].iter().collect()
    }

    /// One argument: `{…}` or a single token, converted; `None` when
    /// something in it can't be converted
    fn arg(&mut self) -> Option<String> {
        self.skip_spaces();
        match self.peek()? {
            '{' => {
                self.i += 1;
                let out = self.until('}')?;
                self.i += 1;
                Some(out)
            }
            '\\' => {
                self.i += 1;
                let n = self.name();
                self.command(&n)
            }
            c => {
                self.i += 1;
                Some(c.to_string())
            }
        }
    }

    /// The raw text of an argument (for `\text`, `\mathbb`)
    fn raw_arg(&mut self) -> Option<String> {
        self.skip_spaces();
        if self.peek()? != '{' {
            let c = self.peek()?;
            self.i += 1;
            return Some(c.to_string());
        }
        self.i += 1;
        let mut depth = 1;
        let start = self.i;
        while let Some(c) = self.peek() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let s: String = self.s[start..self.i].iter().collect();
                        self.i += 1;
                        return Some(s);
                    }
                }
                _ => {}
            }
            self.i += 1;
        }
        None
    }

    /// Everything until `end` (not taken)
    fn until(&mut self, end: char) -> Option<String> {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == end {
                return Some(out);
            }
            out.push_str(&self.token()?);
        }
        if end == '\0' {
            Some(out)
        } else {
            None
        }
    }

    fn script(&mut self, map: fn(char) -> Option<char>, mark: char) -> Option<String> {
        let arg = self.arg()?;
        let small: Option<String> = arg.chars().map(map).collect();
        Some(match small {
            Some(s) if !s.is_empty() => s,
            // No small version of every character: x^(n+1), x_(ij)
            _ if arg.chars().count() == 1 => format!("{mark}{arg}"),
            _ => format!("{mark}({arg})"),
        })
    }

    fn command(&mut self, name: &str) -> Option<String> {
        if let Some(s) = symbol(name) {
            return Some(s.to_string());
        }
        if FUNCTIONS.contains(&name) {
            return Some(name.to_string());
        }
        if let Some(a) = accent(name) {
            let arg = self.arg()?;
            let mut chars = arg.chars();
            let first = chars.next()?;
            return Some(format!("{first}{a}{}", chars.collect::<String>()));
        }
        match name {
            "frac" | "dfrac" | "tfrac" => {
                let (a, b) = (self.arg()?, self.arg()?);
                let wrap = |s: String| {
                    if s.chars().count() > 1 && s.chars().any(|c| "+-−=".contains(c)) {
                        format!("({s})")
                    } else {
                        s
                    }
                };
                Some(format!("{}/{}", wrap(a), wrap(b)))
            }
            "sqrt" => {
                let arg = self.arg()?;
                Some(if arg.chars().count() > 1 { format!("√({arg})") } else { format!("√{arg}") })
            }
            "mathbb" => self.raw_arg()?.chars().map(blackboard).collect(),
            "mathcal" => self.raw_arg()?.chars().map(calligraphic).collect(),
            "text" | "textrm" | "mathrm" | "operatorname" | "mathit" | "mathbf" | "boldsymbol" | "bm" | "mbox"
            | "mathsf" | "mathtt" => {
                let raw = self.raw_arg()?;
                if name.starts_with("text") || name == "mbox" {
                    Some(raw)
                } else {
                    Some(convert_inner(&raw)?)
                }
            }
            "left" | "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "displaystyle"
            | "limits" | "nolimits" => {
                // The delimiter after \left and \right stays; `.` is none
                if (name == "left" || name == "right") && self.peek() == Some('.') {
                    self.i += 1;
                }
                Some(String::new())
            }
            _ => None,
        }
    }

    fn token(&mut self) -> Option<String> {
        let c = self.peek()?;
        self.i += 1;
        match c {
            '\\' => {
                let n = self.name();
                self.command(&n)
            }
            '^' => self.script(sup, '^'),
            '_' => self.script(sub, '_'),
            '{' => {
                let inner = self.until('}')?;
                self.i += 1;
                Some(inner)
            }
            '-' => Some("−".into()),
            '~' => Some(" ".into()),
            c => Some(c.to_string()),
        }
    }
}

fn convert_inner(tex: &str) -> Option<String> {
    let chars: Vec<char> = tex.chars().collect();
    let mut p = Parser { s: &chars, i: 0 };
    let out = p.until('\0')?;
    // Spaces around binary operators and relations stay as written
    Some(out)
}

/// Environments that only arrange lines: their lines are converted one by one
const LINE_ENVS: &[&str] = &[
    "equation",
    "equation*",
    "split",
    "aligned",
    "align",
    "align*",
    "gather",
    "gather*",
    "gathered",
    "multline",
    "multline*",
    "eqnarray",
    "eqnarray*",
];

/// TeX math as Unicode, or the TeX when part of it can't be converted.
/// Equations with several lines (`split`, `aligned`) give a line each;
/// `\tag{2.1}` becomes `(2.1)`.
pub fn convert(tex: &str) -> String {
    let mut t = tex.trim().to_string();
    for env in LINE_ENVS {
        t = t.replace(&format!("\\begin{{{env}}}"), "").replace(&format!("\\end{{{env}}}"), "");
    }
    let tag = regex::Regex::new(r"\\tag\*?\{([^}]*)\}").expect("a regex");
    let t = tag.replace_all(&t, "\\quad ($1)").to_string();
    let mut lines = Vec::new();
    for line in t.split("\\\\").map(|l| l.replace('&', "")) {
        if line.trim().is_empty() {
            continue;
        }
        match convert_inner(line.trim()) {
            Some(s) if !s.contains('\\') => lines.push(s.split_whitespace().collect::<Vec<_>>().join(" ")),
            _ => return tex.to_string(),
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tex_to_unicode() {
        for (tex, want) in [
            (r"\alpha + \beta", "α + β"),
            (r"x^2 + y_i", "x² + yᵢ"),
            (r"e^{i\pi} + 1 = 0", "e^(iπ) + 1 = 0"),
            (r"x_{ij}", "xᵢⱼ"),
            (r"\sum_{i=1}^n x_i", "∑ᵢ₌₁ⁿ xᵢ"),
            (r"\frac{a}{b}", "a/b"),
            (r"\frac{a+b}{2}", "(a+b)/2"),
            (r"\frac{P(A \cap B)}{P(B)}", "P(A ∩ B)/P(B)"),
            (r"\sqrt{x}", "√x"),
            (r"\sqrt{x+1}", "√(x+1)"),
            (r"x \in \mathbb{R}", "x ∈ ℝ"),
            (r"\hat{x}", "x̂"),
            (r"a \leq b \to \infty", "a ≤ b → ∞"),
            (r"\log x", "log x"),
            (r"\text{if } x > 0", "if x > 0"),
            (r"\left( a \right)", "( a )"),
            (r"P(A \mid B)", "P(A ∣ B)"),
            (r"x - y", "x − y"),
            (
                r"\begin{equation} P(A \cap B) = P(A | B)P(B). \tag{2.1} \end{equation}",
                "P(A ∩ B) = P(A | B)P(B). (2.1)",
            ),
            (r"\begin{split} a & = b \\ c & = d \end{split}", "a = b\nc = d"),
        ] {
            assert_eq!(convert(tex), want, "{tex}");
        }
    }

    #[test]
    fn what_it_cant_convert_stays_tex() {
        for tex in [r"\begin{pmatrix} 1 \\ 2 \end{pmatrix}", r"\nosuchmacro{x}", r"\frac{a}"] {
            assert_eq!(convert(tex), tex);
        }
    }
}
