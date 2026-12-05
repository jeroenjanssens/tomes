//! Presentation MathML → TeX: fallback when alttext contains unknown macros.
//!
//! Used by `formats/html.rs` `mathml_tex`: if the alttext has a `\cmd` that
//! unimath and MathJax don't handle (a paper-specific macro like `\colim` or
//! `\FinReal`), we build TeX from the MathML instead.  LaTeXML expands those
//! macros — `\colim` becomes `<mo>colim</mo>`, `\FinReal` becomes
//! `<mi>𝖥𝗂𝗇𝖱𝖾𝖺𝗅</mi>` — so the MathML carries the full meaning.

use ego_tree::NodeRef;
use scraper::{node::Element, Node};

// ---------------------------------------------------------------- known set

/// Every `\command` that unimath and MathJax handle natively.  An alttext
/// whose every `\cmd` is on this list (or is a single non-letter character
/// like `\{`) uses the alttext as-is; otherwise the MathML is converted.
///
/// Covers unimath's tables plus the AMS/LaTeX commands that MathJax loads but
/// unimath doesn't yet render (marked "extra").
static KNOWN: &[&str] = &[
    // loosely alphabetical for readability; linear scan, so order does not matter
    "Big",
    "Bigg",
    "Bigl",
    "Bigr",
    "Delta",
    "Gamma",
    "Im",
    "Lambda",
    "Leftarrow",
    "Leftrightarrow",
    "Longleftarrow",
    "Longleftrightarrow",
    "Longrightarrow",
    "Omega",
    "Phi",
    "Pi",
    "Pr",
    "Psi",
    "Re",
    "Rightarrow",
    "Sigma",
    "Theta",
    "Upsilon",
    "Vert",
    "Xi",
    "aleph",
    "alpha",
    "angle",
    "approx",
    "arccos",
    "arcsin",
    "arctan",
    "arg",
    "argmax",
    "argmin",
    "ast",
    "bar",
    "begin",
    "beta",
    "between",
    "big",
    "bigg",
    "bigl",
    "bigr",
    "bigcap",
    "bigcup",
    "bigodot",
    "bigoplus",
    "bigotimes",
    "bigsqcup",
    "bigvee",
    "bigwedge",
    "bm",
    "boldsymbol",
    "bot",
    "boxed",
    "bullet",
    "cap",
    "cdot",
    "cdots",
    "checkmark",
    "chi",
    "circ",
    "circlearrowleft",
    "circlearrowright",
    "cline",
    "cong",
    "coprod",
    "cos",
    "cosh",
    "cot",
    "csc",
    "cup",
    "dagger",
    "ddagger",
    "ddot",
    "ddots",
    "deg",
    "degree",
    "delta",
    "det",
    "dfrac",
    "diamond",
    "dim",
    "displaystyle",
    "div",
    "dot",
    "doteq",
    "dots",
    "downarrow",
    "ell",
    "emptyset",
    "end",
    "epsilon",
    "eqcolon",
    "eqref",
    "equiv",
    "eta",
    "exists",
    "exp",
    "flat",
    "forall",
    "frac",
    "gamma",
    "gcd",
    "ge",
    "geq",
    "geqslant",
    "gets",
    "gg",
    "hat",
    "hbar",
    "hline",
    "hookleftarrow",
    "hookrightarrow",
    "hphantom",
    "hspace",
    "iff",
    "iint",
    "imath",
    "implies",
    "in",
    "inf",
    "infty",
    "int",
    "iota",
    "jmath",
    "kappa",
    "ker",
    "label",
    "lambda",
    "land",
    "langle",
    "lceil",
    "ldots",
    "le",
    "left",
    "leftarrow",
    "leftharpoondown",
    "leftharpoonup",
    "leftrightarrow",
    "leftrightharpoons",
    "leq",
    "leqslant",
    "lfloor",
    "lhd",
    "lim",
    "limits",
    "ll",
    "ln",
    "lnot",
    "log",
    "longleftarrow",
    "longleftrightarrow",
    "longmapsto",
    "longrightarrow",
    "lor",
    "lvert",
    "lVert",
    "mapsto",
    "mathbb",
    "mathbf",
    "mathcal",
    "mathfrak",
    "mathit",
    "mathrm",
    "mathring",
    "mathscr",
    "mathsf",
    "mathtt",
    "max",
    "mbox",
    "mid",
    "min",
    "mp",
    "mu",
    "multimap",
    "nabla",
    "natural",
    "ne",
    "nearrow",
    "neg",
    "neq",
    "nexists",
    "ni",
    "ngeq",
    "nleq",
    "nolimits",
    "nonumber",
    "not",
    "notin",
    "nu",
    "nwarrow",
    "oint",
    "omega",
    "operatorname",
    "oplus",
    "otimes",
    "overbrace",
    "overleftarrow",
    "overline",
    "overrightarrow",
    "overset",
    "parallel",
    "partial",
    "perp",
    "phantom",
    "phi",
    "pi",
    "pitchfork",
    "pm",
    "pmod",
    "prec",
    "preccurlyeq",
    "preceq",
    "prime",
    "prod",
    "propto",
    "psi",
    "quad",
    "qquad",
    "rangle",
    "rceil",
    "ref",
    "rfloor",
    "rhd",
    "rho",
    "right",
    "rightharpoondown",
    "rightharpoonup",
    "rightleftharpoons",
    "rvert",
    "rVert",
    "searrow",
    "sec",
    "setminus",
    "sharp",
    "sigma",
    "sim",
    "simeq",
    "sin",
    "sinh",
    "smash",
    "spadesuit",
    "sqcap",
    "sqcup",
    "sqsubseteq",
    "sqsupseteq",
    "sqrt",
    "stackrel",
    "star",
    "substack",
    "subset",
    "subseteq",
    "succ",
    "succcurlyeq",
    "succeq",
    "sum",
    "sup",
    "supset",
    "supseteq",
    "swarrow",
    "tag",
    "tan",
    "tanh",
    "tau",
    "text",
    "textrm",
    "tfrac",
    "therefore",
    "theta",
    "tilde",
    "times",
    "to",
    "top",
    "triangledown",
    "triangleleft",
    "trianglelefteq",
    "triangleq",
    "triangleright",
    "trianglerighteq",
    "underbrace",
    "underset",
    "unlhd",
    "unrhd",
    "uparrow",
    "upharpoonright",
    "upsilon",
    "varepsilon",
    "varnothing",
    "varphi",
    "varpi",
    "varrho",
    "varsigma",
    "vartheta",
    "vdots",
    "vec",
    "vee",
    "vert",
    "vphantom",
    "vspace",
    "wedge",
    "widehat",
    "widetilde",
    "wp",
    "xi",
    "xleftarrow",
    "xrightarrow",
    "zeta",
];

/// Returns true if every `\command` in `tex` is on the known list.
/// Single non-letter control sequences like `\{` and `\\` are always OK.
pub fn all_commands_known(tex: &str) -> bool {
    let mut s = tex;
    while let Some(pos) = s.find('\\') {
        s = &s[pos + 1..];
        if s.is_empty() {
            break;
        }
        let first = s.chars().next().unwrap();
        if !first.is_ascii_alphabetic() {
            // \{, \}, \,, \\, \_, \^, etc. — always standard
            s = &s[first.len_utf8()..];
            continue;
        }
        let end = s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len());
        let name = &s[..end];
        if !KNOWN.contains(&name) {
            return false;
        }
        s = &s[end..];
    }
    true
}

// ---------------------------------------------------------------- converter

/// Convert a `<math>` element's presentation MathML to TeX.
/// Traverses presentation MathML, skipping `<annotation>` elements.
pub fn mathml_to_tex(math_node: NodeRef<Node>) -> String {
    // <math> may wrap a <semantics> element
    let first = math_node.children().find(|n| matches!(n.value(), Node::Element(_)));
    match first {
        Some(n) if n.value().as_element().map(|e| e.name()) == Some("semantics") => convert_semantics(n),
        Some(n) => convert(n),
        None => String::new(),
    }
}

fn convert_semantics(node: NodeRef<Node>) -> String {
    // First element child of <semantics> that is not an annotation
    let first = node.children().filter(|n| matches!(n.value(), Node::Element(_))).find(|n| {
        let name = n.value().as_element().map(|e| e.name()).unwrap_or("");
        name != "annotation" && name != "annotation-xml"
    });
    first.map(convert).unwrap_or_default()
}

fn convert(node: NodeRef<Node>) -> String {
    match node.value() {
        Node::Element(el) => convert_element(node, el),
        Node::Text(t) => t.chars().filter(|c| !is_invisible(*c)).collect(),
        _ => String::new(),
    }
}

fn convert_element(node: NodeRef<Node>, el: &Element) -> String {
    match el.name() {
        "mrow" | "mstyle" | "mpadded" | "menclose" => convert_children(node),
        "semantics" => convert_semantics(node),
        "mi" => convert_mi(node, el),
        "mn" => text_of(node),
        "mo" => convert_mo(node),
        "mtext" => {
            let t = text_of(node);
            if t.trim().is_empty() {
                String::new()
            } else {
                format!("\\text{{{t}}}")
            }
        }
        "msub" => convert_sub(node),
        "msup" => convert_sup(node),
        "msubsup" => convert_subsup(node),
        "mfrac" => convert_frac(node),
        "msqrt" => format!("\\sqrt{{{}}}", convert_children(node)),
        "mroot" => convert_root(node),
        "mover" => convert_over(node, el),
        "munder" => convert_under(node, el),
        "munderover" => convert_underover(node),
        "mtable" => convert_table(node),
        "mtr" => convert_children(node),
        "mtd" => convert_children(node),
        "mspace" => " ".into(),
        "mphantom" => String::new(),
        "mfenced" => convert_fenced(node, el),
        "annotation" | "annotation-xml" => String::new(),
        _ => convert_children(node),
    }
}

fn convert_children(node: NodeRef<Node>) -> String {
    // If the previous fragment ends with an ASCII letter (a TeX command name like
    // `\in`) and the next fragment starts with one (an identifier like `A`), insert
    // a space to avoid merging them into an undefined command (`\inA`).
    let mut out = String::new();
    for part in node.children().map(convert) {
        if part.is_empty() {
            continue;
        }
        if !out.is_empty() {
            let prev_alpha = out.chars().next_back().map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
            let next_alpha = part.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
            if prev_alpha && next_alpha {
                out.push(' ');
            }
        }
        out.push_str(&part);
    }
    out
}

fn elem_children(node: NodeRef<Node>) -> Vec<NodeRef<Node>> {
    node.children().filter(|n| matches!(n.value(), Node::Element(_))).collect()
}

fn text_of(node: NodeRef<Node>) -> String {
    let mut s = String::new();
    for d in node.descendants() {
        if let Node::Text(t) = d.value() {
            s.push_str(t);
        }
    }
    s
}

/// Invisible Unicode operators that LaTeXML injects between terms
fn is_invisible(c: char) -> bool {
    matches!(
        c as u32,
        0x2061 // function application ⁡
        | 0x2062 // invisible times ⁢
        | 0x2063 // invisible separator ⁣
        | 0x2064 // invisible plus ⁤
        | 0x200B // zero-width space ​
    )
}

// ---------------------------------------------------------------- mi / mn / mo

fn convert_mi(node: NodeRef<Node>, el: &Element) -> String {
    let text = text_of(node);
    if text.is_empty() {
        return String::new();
    }

    // Try to decode mathematical alphanumeric characters (𝖥𝗂𝗇𝖱𝖾𝖺𝗅 → FinReal)
    if let Some(tex) = decode_math_alpha_string(&text) {
        return tex;
    }

    let count = text.chars().count();

    if count == 1 {
        let ch = text.chars().next().unwrap();
        return convert_single_char(ch, el.attr("mathvariant"));
    }

    // Multi-letter mi: apply mathvariant or use \mathrm
    let all_ascii = text.chars().all(|c| c.is_ascii_alphabetic() || c == '-');
    if all_ascii {
        let wrap = match el.attr("mathvariant") {
            Some("bold") => "mathbf",
            Some("sans-serif") => "mathsf",
            Some("monospace") => "mathtt",
            Some("fraktur") => "mathfrak",
            Some("double-struck") => "mathbb",
            Some("script") => "mathcal",
            _ => "mathrm",
        };
        return format!("\\{wrap}{{{text}}}");
    }

    // Mixed or unknown: decode char by char
    text.chars().map(|c| convert_single_char(c, None)).collect()
}

fn convert_mo(node: NodeRef<Node>) -> String {
    let raw = text_of(node);

    // Drop fully invisible content
    let visible: String = raw.chars().filter(|c| !is_invisible(*c)).collect();
    if visible.is_empty() {
        return String::new();
    }

    // Multi-letter ASCII operator (e.g. "colim", "hom") → \operatorname
    let count = visible.chars().count();
    if count > 1
        && visible.chars().all(|c| c.is_ascii_alphabetic() || c.is_ascii_digit())
        && visible.chars().next().map(|c| c.is_ascii_alphabetic()) == Some(true)
    {
        return format!("\\operatorname{{{visible}}}");
    }

    // Single character: map to TeX
    if count == 1 {
        let ch = visible.chars().next().unwrap();
        return single_char_tex(ch);
    }

    // Multiple characters: convert each
    visible.chars().map(single_char_tex).collect()
}

fn convert_single_char(ch: char, mathvariant: Option<&str>) -> String {
    // Greek letters
    if let Some(cmd) = greek_char_tex(ch) {
        return match mathvariant {
            Some("bold") => format!("\\boldsymbol{{{cmd}}}"),
            _ => cmd.to_string(),
        };
    }

    // ASCII letter
    if ch.is_ascii_alphabetic() {
        return match mathvariant {
            Some("bold") => format!("\\mathbf{{{ch}}}"),
            Some("normal") => format!("\\mathrm{{{ch}}}"),
            Some("sans-serif") => format!("\\mathsf{{{ch}}}"),
            Some("monospace") => format!("\\mathtt{{{ch}}}"),
            Some("fraktur") => format!("\\mathfrak{{{ch}}}"),
            Some("double-struck") => format!("\\mathbb{{{ch}}}"),
            Some("script") => format!("\\mathcal{{{ch}}}"),
            _ => ch.to_string(),
        };
    }

    // Digit or punctuation
    if ch.is_ascii_digit() || ch.is_ascii_punctuation() {
        return ch.to_string();
    }

    // Try mathematical alphanumeric (single char)
    if let Some(tex) = decode_math_alpha_string(&ch.to_string()) {
        return tex;
    }

    single_char_tex(ch)
}

/// Map a single Unicode character to its TeX representation
fn single_char_tex(ch: char) -> String {
    match ch {
        // Pass-through ASCII
        c if c.is_ascii_alphanumeric() => c.to_string(),
        '+' | '=' | '(' | ')' | '[' | ']' | '/' | '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' => ch.to_string(),
        '-' | '−' => "-".into(),
        '{' => "\\{".into(),
        '}' => "\\}".into(),
        '|' => "|".into(),
        '&' => "\\&".into(),
        '#' => "\\#".into(),
        '<' => "<".into(),
        '>' => ">".into(),
        // Greek lowercase
        'α' => "\\alpha".into(),
        'β' => "\\beta".into(),
        'γ' => "\\gamma".into(),
        'δ' => "\\delta".into(),
        'ε' | 'ϵ' => "\\epsilon".into(),
        'ζ' => "\\zeta".into(),
        'η' => "\\eta".into(),
        'θ' => "\\theta".into(),
        'ϑ' => "\\vartheta".into(),
        'ι' => "\\iota".into(),
        'κ' => "\\kappa".into(),
        'λ' => "\\lambda".into(),
        'μ' => "\\mu".into(),
        'ν' => "\\nu".into(),
        'ξ' => "\\xi".into(),
        'π' => "\\pi".into(),
        'ϖ' => "\\varpi".into(),
        'ρ' => "\\rho".into(),
        'ϱ' => "\\varrho".into(),
        'σ' => "\\sigma".into(),
        'ς' => "\\varsigma".into(),
        'τ' => "\\tau".into(),
        'υ' => "\\upsilon".into(),
        'φ' | 'ϕ' => "\\phi".into(),
        'χ' => "\\chi".into(),
        'ψ' => "\\psi".into(),
        'ω' => "\\omega".into(),
        // Greek uppercase
        'Γ' => "\\Gamma".into(),
        'Δ' => "\\Delta".into(),
        'Θ' => "\\Theta".into(),
        'Λ' => "\\Lambda".into(),
        'Ξ' => "\\Xi".into(),
        'Π' => "\\Pi".into(),
        'Σ' => "\\Sigma".into(),
        'Υ' => "\\Upsilon".into(),
        'Φ' => "\\Phi".into(),
        'Ψ' => "\\Psi".into(),
        'Ω' => "\\Omega".into(),
        // Blackboard bold BMP exceptions
        'ℝ' => "\\mathbb{R}".into(),
        'ℕ' => "\\mathbb{N}".into(),
        'ℤ' => "\\mathbb{Z}".into(),
        'ℚ' => "\\mathbb{Q}".into(),
        'ℂ' => "\\mathbb{C}".into(),
        'ℙ' => "\\mathbb{P}".into(),
        'ℍ' => "\\mathbb{H}".into(),
        // Script BMP exceptions
        'ℒ' => "\\mathcal{L}".into(),
        'ℛ' => "\\mathcal{R}".into(),
        'ℳ' => "\\mathcal{M}".into(),
        'ℬ' => "\\mathcal{B}".into(),
        'ℰ' => "\\mathcal{E}".into(),
        'ℱ' => "\\mathcal{F}".into(),
        'ℋ' => "\\mathcal{H}".into(),
        'ℐ' => "\\mathcal{I}".into(),
        // Fraktur BMP exceptions
        'ℌ' => "\\mathfrak{H}".into(),
        'ℑ' => "\\mathfrak{I}".into(),
        'ℜ' => "\\mathfrak{R}".into(),
        'ℨ' => "\\mathfrak{Z}".into(),
        // Letter-like symbols
        'ℓ' => "\\ell".into(),
        'ℏ' => "\\hbar".into(),
        '∞' => "\\infty".into(),
        '…' => "\\ldots".into(),
        // Relations
        '∈' => "\\in".into(),
        '∉' => "\\notin".into(),
        '∋' => "\\ni".into(),
        '⊂' => "\\subset".into(),
        '⊃' => "\\supset".into(),
        '⊆' => "\\subseteq".into(),
        '⊇' => "\\supseteq".into(),
        '≤' => "\\leq".into(),
        '≥' => "\\geq".into(),
        '≠' => "\\neq".into(),
        '≈' => "\\approx".into(),
        '∼' => "\\sim".into(),
        '≃' => "\\simeq".into(),
        '≅' => "\\cong".into(),
        '≡' => "\\equiv".into(),
        '∝' => "\\propto".into(),
        '≪' => "\\ll".into(),
        '≫' => "\\gg".into(),
        '≜' => "\\triangleq".into(),
        '≐' => "\\doteq".into(),
        '⊑' => "\\sqsubseteq".into(),
        '⊒' => "\\sqsupseteq".into(),
        '⊏' => "\\sqsubset".into(),
        '⊐' => "\\sqsupset".into(),
        '≺' => "\\prec".into(),
        '≻' => "\\succ".into(),
        '≼' => "\\preceq".into(),
        '≽' => "\\succeq".into(),
        '≲' => "\\lesssim".into(),
        '≳' => "\\gtrsim".into(),
        '⊲' => "\\lhd".into(),
        '⊳' => "\\rhd".into(),
        '⊴' => "\\unlhd".into(),
        '⊵' => "\\unrhd".into(),
        // Arrows
        '→' => "\\to".into(),
        '←' => "\\leftarrow".into(),
        '↔' => "\\leftrightarrow".into(),
        '⇒' => "\\Rightarrow".into(),
        '⇐' => "\\Leftarrow".into(),
        '⇔' => "\\Leftrightarrow".into(),
        '↦' => "\\mapsto".into(),
        '↑' => "\\uparrow".into(),
        '↓' => "\\downarrow".into(),
        '↗' => "\\nearrow".into(),
        '↘' => "\\searrow".into(),
        '↙' => "\\swarrow".into(),
        '↖' => "\\nwarrow".into(),
        '⇑' => "\\Uparrow".into(),
        '⇓' => "\\Downarrow".into(),
        '⟶' => "\\longrightarrow".into(),
        '⟵' => "\\longleftarrow".into(),
        '⟷' => "\\longleftrightarrow".into(),
        '⟹' => "\\Longrightarrow".into(),
        '⟸' => "\\Longleftarrow".into(),
        '⟺' => "\\Longleftrightarrow".into(),
        '↪' => "\\hookrightarrow".into(),
        '↩' => "\\hookleftarrow".into(),
        '⇀' => "\\rightharpoonup".into(),
        '⇁' => "\\rightharpoondown".into(),
        '↼' => "\\leftharpoonup".into(),
        '↽' => "\\leftharpoondown".into(),
        '⇌' => "\\rightleftharpoons".into(),
        '↾' => "\\upharpoonright".into(),
        '↝' => "\\rightsquigarrow".into(),
        // Binary operations
        '×' => "\\times".into(),
        '÷' => "\\div".into(),
        '·' | '⋅' => "\\cdot".into(),
        '∘' => "\\circ".into(),
        '⊕' => "\\oplus".into(),
        '⊗' => "\\otimes".into(),
        '⊖' => "\\ominus".into(),
        '⊙' => "\\odot".into(),
        '∪' => "\\cup".into(),
        '∩' => "\\cap".into(),
        '⊔' => "\\sqcup".into(),
        '⊓' => "\\sqcap".into(),
        '∖' => "\\setminus".into(),
        '∧' => "\\wedge".into(),
        '∨' => "\\vee".into(),
        '¬' => "\\neg".into(),
        '±' => "\\pm".into(),
        '∓' => "\\mp".into(),
        '⋆' => "\\star".into(),
        '∗' => "\\ast".into(),
        '•' => "\\bullet".into(),
        '⊸' => "\\multimap".into(),
        '◁' => "\\triangleleft".into(),
        '▷' => "\\triangleright".into(),
        '△' => "\\vartriangle".into(),
        '▽' => "\\triangledown".into(),
        '⋄' => "\\diamond".into(),
        '⊎' => "\\uplus".into(),
        // Large operators
        '∑' => "\\sum".into(),
        '∏' => "\\prod".into(),
        '∐' => "\\coprod".into(),
        '∫' => "\\int".into(),
        '∬' => "\\iint".into(),
        '∮' => "\\oint".into(),
        '⋃' => "\\bigcup".into(),
        '⋂' => "\\bigcap".into(),
        '⋁' => "\\bigvee".into(),
        '⋀' => "\\bigwedge".into(),
        '⨆' => "\\bigsqcup".into(),
        '⨁' => "\\bigoplus".into(),
        '⨂' => "\\bigotimes".into(),
        '⨀' => "\\bigodot".into(),
        // Misc math
        '∂' => "\\partial".into(),
        '∇' => "\\nabla".into(),
        '∀' => "\\forall".into(),
        '∃' => "\\exists".into(),
        '∄' => "\\nexists".into(),
        '∅' | '⌀' => "\\emptyset".into(),
        '⋯' => "\\cdots".into(),
        '⋮' => "\\vdots".into(),
        '⋱' => "\\ddots".into(),
        '′' => "\\prime".into(),
        '∠' => "\\angle".into(),
        '°' => "\\degree".into(),
        '⊤' => "\\top".into(),
        '⊥' => "\\bot".into(),
        '⟂' => "\\perp".into(),
        '∣' => "\\mid".into(),
        '∥' => "\\parallel".into(),
        '⟨' => "\\langle".into(),
        '⟩' => "\\rangle".into(),
        '⌈' => "\\lceil".into(),
        '⌉' => "\\rceil".into(),
        '⌊' => "\\lfloor".into(),
        '⌋' => "\\rfloor".into(),
        '‖' => "\\Vert".into(),
        '√' => "\\surd".into(),
        '†' => "\\dagger".into(),
        '‡' => "\\ddagger".into(),
        '♭' => "\\flat".into(),
        '♮' => "\\natural".into(),
        '♯' => "\\sharp".into(),
        '≀' => "\\wr".into(),
        // Spaces → space
        '\u{00A0}' | '\u{2009}' | '\u{200A}' | '\u{2002}' | '\u{2003}' => " ".into(),
        // Unknown: output as-is
        c => c.to_string(),
    }
}

fn greek_char_tex(ch: char) -> Option<&'static str> {
    Some(match ch {
        'α' => "\\alpha",
        'β' => "\\beta",
        'γ' => "\\gamma",
        'δ' => "\\delta",
        'ε' => "\\varepsilon",
        'ϵ' => "\\epsilon",
        'ζ' => "\\zeta",
        'η' => "\\eta",
        'θ' => "\\theta",
        'ϑ' => "\\vartheta",
        'ι' => "\\iota",
        'κ' => "\\kappa",
        'λ' => "\\lambda",
        'μ' => "\\mu",
        'ν' => "\\nu",
        'ξ' => "\\xi",
        'π' => "\\pi",
        'ϖ' => "\\varpi",
        'ρ' => "\\rho",
        'ϱ' => "\\varrho",
        'σ' => "\\sigma",
        'ς' => "\\varsigma",
        'τ' => "\\tau",
        'υ' => "\\upsilon",
        'φ' => "\\varphi",
        'ϕ' => "\\phi",
        'χ' => "\\chi",
        'ψ' => "\\psi",
        'ω' => "\\omega",
        'Γ' => "\\Gamma",
        'Δ' => "\\Delta",
        'Θ' => "\\Theta",
        'Λ' => "\\Lambda",
        'Ξ' => "\\Xi",
        'Π' => "\\Pi",
        'Σ' => "\\Sigma",
        'Υ' => "\\Upsilon",
        'Φ' => "\\Phi",
        'Ψ' => "\\Psi",
        'Ω' => "\\Omega",
        _ => return None,
    })
}

// ---------------------------------------------------------------- subscripts / superscripts

fn convert_sub(node: NodeRef<Node>) -> String {
    let ch = elem_children(node);
    if ch.len() < 2 {
        return convert_children(node);
    }
    let base = convert(ch[0]);
    let sub = convert(ch[1]);
    format!("{base}_{{{sub}}}")
}

fn convert_sup(node: NodeRef<Node>) -> String {
    let ch = elem_children(node);
    if ch.len() < 2 {
        return convert_children(node);
    }
    let base = convert(ch[0]);
    let sup = convert(ch[1]);
    format!("{base}^{{{sup}}}")
}

fn convert_subsup(node: NodeRef<Node>) -> String {
    let ch = elem_children(node);
    if ch.len() < 3 {
        return convert_children(node);
    }
    let base = convert(ch[0]);
    let sub = convert(ch[1]);
    let sup = convert(ch[2]);
    format!("{base}_{{{sub}}}^{{{sup}}}")
}

// ---------------------------------------------------------------- fractions / roots

fn convert_frac(node: NodeRef<Node>) -> String {
    let ch = elem_children(node);
    if ch.len() < 2 {
        return convert_children(node);
    }
    let num = convert(ch[0]);
    let den = convert(ch[1]);
    format!("\\frac{{{num}}}{{{den}}}")
}

fn convert_root(node: NodeRef<Node>) -> String {
    // <mroot> children: radicand, index
    let ch = elem_children(node);
    if ch.len() < 2 {
        return format!("\\sqrt{{{}}}", convert_children(node));
    }
    let radicand = convert(ch[0]);
    let index = convert(ch[1]);
    format!("\\sqrt[{index}]{{{radicand}}}")
}

// ---------------------------------------------------------------- over / under

fn convert_over(node: NodeRef<Node>, el: &Element) -> String {
    let ch = elem_children(node);
    if ch.len() < 2 {
        return convert_children(node);
    }
    let base = convert(ch[0]);
    let over_text: String = text_of(ch[1]).chars().filter(|c| !is_invisible(*c)).collect();

    if el.attr("accent").unwrap_or("") == "true" {
        let cmd = match over_text.as_str() {
            "¯" | "\u{305}" => "bar",
            "^" | "ˆ" | "\u{302}" => "hat",
            "~" | "˜" | "\u{303}" => "tilde",
            "→" | "⃗" => "vec",
            "˙" | "\u{307}" => "dot",
            "¨" | "\u{308}" => "ddot",
            _ => "hat",
        };
        return format!("\\{cmd}{{{base}}}");
    }

    if over_text.contains('¯') || over_text == "\u{305}" {
        format!("\\overline{{{base}}}")
    } else {
        let over_tex = convert(ch[1]);
        format!("\\overset{{{over_tex}}}{{{base}}}")
    }
}

fn convert_under(node: NodeRef<Node>, el: &Element) -> String {
    let ch = elem_children(node);
    if ch.len() < 2 {
        return convert_children(node);
    }
    let base_text: String = text_of(ch[0]).chars().filter(|c| !is_invisible(*c)).collect();
    let base = convert(ch[0]);
    let under_tex = convert(ch[1]);

    let _ = el;

    if is_limit_op(&base_text) {
        format!("{base}_{{{under_tex}}}")
    } else {
        format!("\\underset{{{under_tex}}}{{{base}}}")
    }
}

fn convert_underover(node: NodeRef<Node>) -> String {
    let ch = elem_children(node);
    if ch.len() < 3 {
        return convert_children(node);
    }
    let base = convert(ch[0]);
    let under = convert(ch[1]);
    let over = convert(ch[2]);
    format!("{base}_{{{under}}}^{{{over}}}")
}

fn is_limit_op(s: &str) -> bool {
    s.trim()
        .chars()
        .any(|c| matches!(c, '∑' | '∏' | '∐' | '∫' | '∬' | '∮' | '⋃' | '⋂' | '⋁' | '⋀' | '⨆' | '⨁' | '⨂' | '⨀' | '⊎'))
}

// ---------------------------------------------------------------- table

fn convert_table(node: NodeRef<Node>) -> String {
    let rows: Vec<Vec<NodeRef<Node>>> = node
        .children()
        .filter(|n| n.value().as_element().map(|e| e.name() == "mtr").unwrap_or(false))
        .map(|row| {
            row.children().filter(|n| n.value().as_element().map(|e| e.name() == "mtd").unwrap_or(false)).collect()
        })
        .collect();

    if rows.is_empty() {
        return String::new();
    }

    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(1);

    if ncols == 1 {
        let lines: Vec<String> = rows.iter().map(|r| r.iter().map(|c| convert(*c)).collect::<String>()).collect();
        return lines.join(" \\\\ ");
    }

    // Two or more columns: use \begin{aligned}
    let mut out = String::from("\\begin{aligned}");
    for (i, row) in rows.iter().enumerate() {
        let cells: Vec<String> = row.iter().map(|c| convert(*c)).collect();
        out.push_str(&cells.join(" & "));
        if i + 1 < rows.len() {
            out.push_str(" \\\\ ");
        }
    }
    out.push_str("\\end{aligned}");
    out
}

// ---------------------------------------------------------------- fenced

fn convert_fenced(node: NodeRef<Node>, el: &Element) -> String {
    let open = el.attr("open").unwrap_or("(");
    let close = el.attr("close").unwrap_or(")");
    let sep = el.attr("separators").unwrap_or(",");

    let ch = elem_children(node);
    let inner: Vec<String> = ch.iter().map(|n| convert(*n)).collect();
    let sep_char: String = sep.chars().next().map(|c| c.to_string()).unwrap_or_else(|| ",".into());
    let body = inner.join(&sep_char);

    let left_cmd = delimiter_tex(open);
    let right_cmd = delimiter_tex(close);
    format!("\\left{left_cmd}{body}\\right{right_cmd}")
}

fn delimiter_tex(s: &str) -> &str {
    match s {
        "(" => "(",
        ")" => ")",
        "[" => "[",
        "]" => "]",
        "{" => "\\{",
        "}" => "\\}",
        "|" => "|",
        "⌈" => "\\lceil",
        "⌉" => "\\rceil",
        "⌊" => "\\lfloor",
        "⌋" => "\\rfloor",
        "⟨" => "\\langle",
        "⟩" => "\\rangle",
        _ => s,
    }
}

// ---------------------------------------------------------------- math alphanumeric decoding

#[derive(Clone, Copy, PartialEq)]
enum MathStyle {
    SansSerif,
    SansSerifBold,
    Bold,
    Italic,
    BoldItalic,
    Script,
    BoldScript,
    Fraktur,
    BoldFraktur,
    DoubleStruck,
    Monospace,
    BoldGreekCapital,
    BoldGreekLower,
}

/// Decode a string of mathematical alphanumeric Unicode characters.
/// Returns `Some(tex)` if all chars decode to the same style, else `None`.
fn decode_math_alpha_string(s: &str) -> Option<String> {
    if s.is_empty() {
        return None;
    }
    let mut style = None;
    let mut base = String::new();

    for ch in s.chars() {
        let (sty, bc) = decode_math_alpha_char(ch)?;
        match style {
            None => style = Some(sty),
            Some(ref prev) if *prev == sty => {}
            _ => return None,
        }
        base.push(bc);
    }

    let sty = style?;
    Some(math_style_tex(sty, &base))
}

fn math_style_tex(sty: MathStyle, base: &str) -> String {
    match sty {
        MathStyle::SansSerif => format!("\\mathsf{{{base}}}"),
        MathStyle::SansSerifBold => format!("\\mathsf{{{base}}}"),
        MathStyle::Bold => format!("\\mathbf{{{base}}}"),
        MathStyle::Italic => format!("\\mathit{{{base}}}"),
        MathStyle::BoldItalic => format!("\\boldsymbol{{{base}}}"),
        MathStyle::Script | MathStyle::BoldScript => format!("\\mathcal{{{base}}}"),
        MathStyle::Fraktur | MathStyle::BoldFraktur => format!("\\mathfrak{{{base}}}"),
        MathStyle::DoubleStruck => format!("\\mathbb{{{base}}}"),
        MathStyle::Monospace => format!("\\mathtt{{{base}}}"),
        MathStyle::BoldGreekCapital | MathStyle::BoldGreekLower => {
            // Expand base as individual commands, then wrap with boldsymbol
            let expanded: String = base
                .chars()
                .map(|c| greek_char_tex(c).map(|s| s.to_string()).unwrap_or_else(|| c.to_string()))
                .collect();
            format!("\\boldsymbol{{{expanded}}}")
        }
    }
}

/// Decode a single mathematical alphanumeric Unicode character.
/// Returns (style, base_char) or None if not a recognized math alphanumeric.
fn decode_math_alpha_char(ch: char) -> Option<(MathStyle, char)> {
    let cp = ch as u32;

    if (0x1D400..=0x1D7FF).contains(&cp) {
        // Bold Latin A-Z (1D400-1D419), a-z (1D41A-1D433)
        if (0x1D400..=0x1D419).contains(&cp) {
            return Some((MathStyle::Bold, char::from_u32('A' as u32 + cp - 0x1D400)?));
        }
        if (0x1D41A..=0x1D433).contains(&cp) {
            return Some((MathStyle::Bold, char::from_u32('a' as u32 + cp - 0x1D41A)?));
        }
        // Italic Latin A-Z (1D434-1D44D), a-z (1D44E-1D467)
        if (0x1D434..=0x1D44D).contains(&cp) {
            return Some((MathStyle::Italic, char::from_u32('A' as u32 + cp - 0x1D434)?));
        }
        if (0x1D44E..=0x1D467).contains(&cp) {
            if cp == 0x1D455 {
                return None; // h → ℎ in BMP
            }
            return Some((MathStyle::Italic, char::from_u32('a' as u32 + cp - 0x1D44E)?));
        }
        // Bold Italic Latin A-Z (1D468-1D481), a-z (1D482-1D49B)
        if (0x1D468..=0x1D481).contains(&cp) {
            return Some((MathStyle::BoldItalic, char::from_u32('A' as u32 + cp - 0x1D468)?));
        }
        if (0x1D482..=0x1D49B).contains(&cp) {
            return Some((MathStyle::BoldItalic, char::from_u32('a' as u32 + cp - 0x1D482)?));
        }
        // Script Latin A-Z (1D49C-1D4B5), a-z (1D4B6-1D4CF)
        if (0x1D49C..=0x1D4B5).contains(&cp) {
            return Some((MathStyle::Script, char::from_u32('A' as u32 + cp - 0x1D49C)?));
        }
        if (0x1D4B6..=0x1D4CF).contains(&cp) {
            return Some((MathStyle::Script, char::from_u32('a' as u32 + cp - 0x1D4B6)?));
        }
        // Bold Script Latin A-Z (1D4D0-1D4E9), a-z (1D4EA-1D503)
        if (0x1D4D0..=0x1D4E9).contains(&cp) {
            return Some((MathStyle::BoldScript, char::from_u32('A' as u32 + cp - 0x1D4D0)?));
        }
        if (0x1D4EA..=0x1D503).contains(&cp) {
            return Some((MathStyle::BoldScript, char::from_u32('a' as u32 + cp - 0x1D4EA)?));
        }
        // Fraktur Latin A-Z (1D504-1D51C), a-z (1D51E-1D537)
        if (0x1D504..=0x1D51C).contains(&cp) {
            return Some((MathStyle::Fraktur, char::from_u32('A' as u32 + cp - 0x1D504)?));
        }
        if (0x1D51E..=0x1D537).contains(&cp) {
            return Some((MathStyle::Fraktur, char::from_u32('a' as u32 + cp - 0x1D51E)?));
        }
        // Double-struck Latin A-Z (1D538-1D551), a-z (1D552-1D56B)
        if (0x1D538..=0x1D551).contains(&cp) {
            return Some((MathStyle::DoubleStruck, char::from_u32('A' as u32 + cp - 0x1D538)?));
        }
        if (0x1D552..=0x1D56B).contains(&cp) {
            return Some((MathStyle::DoubleStruck, char::from_u32('a' as u32 + cp - 0x1D552)?));
        }
        // Bold Fraktur Latin A-Z (1D56C-1D585), a-z (1D586-1D59F)
        if (0x1D56C..=0x1D585).contains(&cp) {
            return Some((MathStyle::BoldFraktur, char::from_u32('A' as u32 + cp - 0x1D56C)?));
        }
        if (0x1D586..=0x1D59F).contains(&cp) {
            return Some((MathStyle::BoldFraktur, char::from_u32('a' as u32 + cp - 0x1D586)?));
        }
        // Sans-Serif Latin A-Z (1D5A0-1D5B9), a-z (1D5BA-1D5D3)
        if (0x1D5A0..=0x1D5B9).contains(&cp) {
            return Some((MathStyle::SansSerif, char::from_u32('A' as u32 + cp - 0x1D5A0)?));
        }
        if (0x1D5BA..=0x1D5D3).contains(&cp) {
            return Some((MathStyle::SansSerif, char::from_u32('a' as u32 + cp - 0x1D5BA)?));
        }
        // Sans-Serif Bold Latin A-Z (1D5D4-1D5ED), a-z (1D5EE-1D607)
        if (0x1D5D4..=0x1D5ED).contains(&cp) {
            return Some((MathStyle::SansSerifBold, char::from_u32('A' as u32 + cp - 0x1D5D4)?));
        }
        if (0x1D5EE..=0x1D607).contains(&cp) {
            return Some((MathStyle::SansSerifBold, char::from_u32('a' as u32 + cp - 0x1D5EE)?));
        }
        // Sans-Serif Italic Latin A-Z (1D608-1D621), a-z (1D622-1D63B)
        if (0x1D608..=0x1D621).contains(&cp) {
            return Some((MathStyle::Italic, char::from_u32('A' as u32 + cp - 0x1D608)?));
        }
        if (0x1D622..=0x1D63B).contains(&cp) {
            return Some((MathStyle::Italic, char::from_u32('a' as u32 + cp - 0x1D622)?));
        }
        // Sans-Serif Bold Italic Latin A-Z (1D63C-1D655), a-z (1D656-1D66F)
        if (0x1D63C..=0x1D655).contains(&cp) {
            return Some((MathStyle::BoldItalic, char::from_u32('A' as u32 + cp - 0x1D63C)?));
        }
        if (0x1D656..=0x1D66F).contains(&cp) {
            return Some((MathStyle::BoldItalic, char::from_u32('a' as u32 + cp - 0x1D656)?));
        }
        // Monospace Latin A-Z (1D670-1D689), a-z (1D68A-1D6A3)
        if (0x1D670..=0x1D689).contains(&cp) {
            return Some((MathStyle::Monospace, char::from_u32('A' as u32 + cp - 0x1D670)?));
        }
        if (0x1D68A..=0x1D6A3).contains(&cp) {
            return Some((MathStyle::Monospace, char::from_u32('a' as u32 + cp - 0x1D68A)?));
        }
        // Mathematical Bold Greek capitals: 1D6A8=Alpha ... 1D6C0=Omega
        if (0x1D6A8..=0x1D6C0).contains(&cp) {
            let off = (cp - 0x1D6A8) as usize;
            let greek_caps: &[char] = &[
                'Α', 'Β', 'Γ', 'Δ', 'Ε', 'Ζ', 'Η', 'Θ', 'Ι', 'Κ', 'Λ', 'Μ', 'Ν', 'Ξ', 'Ο', 'Π', 'Ρ', 'Σ', 'Τ', 'Υ',
                'Φ', 'Χ', 'Ψ', 'Ω',
            ];
            if let Some(&base) = greek_caps.get(off) {
                return Some((MathStyle::BoldGreekCapital, base));
            }
        }
        // Mathematical Bold Greek lowercase: 1D6C2=alpha ... 1D6DA=omega
        if (0x1D6C2..=0x1D6DA).contains(&cp) {
            let off = (cp - 0x1D6C2) as usize;
            let greek_lower: &[char] = &[
                'α', 'β', 'γ', 'δ', 'ε', 'ζ', 'η', 'θ', 'ι', 'κ', 'λ', 'μ', 'ν', 'ξ', 'ο', 'π', 'ρ', 'σ', 'τ', 'υ',
                'φ', 'χ', 'ψ', 'ω',
            ];
            if let Some(&base) = greek_lower.get(off) {
                return Some((MathStyle::BoldGreekLower, base));
            }
        }
        // Double-struck digits (1D7D8-1D7E1)
        if (0x1D7D8..=0x1D7E1).contains(&cp) {
            return Some((MathStyle::DoubleStruck, char::from_u32('0' as u32 + cp - 0x1D7D8)?));
        }
    }

    // BMP isolated mathematical alphanumeric chars
    match ch {
        // Double-struck BMP exceptions
        'ℂ' => Some((MathStyle::DoubleStruck, 'C')),
        'ℍ' => Some((MathStyle::DoubleStruck, 'H')),
        'ℕ' => Some((MathStyle::DoubleStruck, 'N')),
        'ℙ' => Some((MathStyle::DoubleStruck, 'P')),
        'ℚ' => Some((MathStyle::DoubleStruck, 'Q')),
        'ℝ' => Some((MathStyle::DoubleStruck, 'R')),
        'ℤ' => Some((MathStyle::DoubleStruck, 'Z')),
        '𝔼' => Some((MathStyle::DoubleStruck, 'E')),
        // Script BMP exceptions
        'ℒ' => Some((MathStyle::Script, 'L')),
        'ℛ' => Some((MathStyle::Script, 'R')),
        'ℳ' => Some((MathStyle::Script, 'M')),
        'ℬ' => Some((MathStyle::Script, 'B')),
        'ℰ' => Some((MathStyle::Script, 'E')),
        'ℱ' => Some((MathStyle::Script, 'F')),
        'ℋ' => Some((MathStyle::Script, 'H')),
        'ℐ' => Some((MathStyle::Script, 'I')),
        'ℯ' => Some((MathStyle::Script, 'e')),
        'ℊ' => Some((MathStyle::Script, 'g')),
        'ℴ' => Some((MathStyle::Script, 'o')),
        // Italic h exception
        'ℎ' => Some((MathStyle::Italic, 'h')),
        // Fraktur BMP exceptions
        'ℌ' => Some((MathStyle::Fraktur, 'H')),
        'ℑ' => Some((MathStyle::Fraktur, 'I')),
        'ℜ' => Some((MathStyle::Fraktur, 'R')),
        'ℨ' => Some((MathStyle::Fraktur, 'Z')),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scraper::Html;

    fn parse_math(html: &str) -> String {
        let doc = Html::parse_fragment(html);
        let math = doc.select(&scraper::Selector::parse("math").unwrap()).next().unwrap();
        mathml_to_tex(*math)
    }

    #[test]
    fn all_commands_known_basic() {
        assert!(all_commands_known(r"\alpha + \beta = \gamma"));
        assert!(all_commands_known(r"\frac{a}{b} \leq \sqrt{c}"));
        assert!(all_commands_known(r"\sum_{i=1}^n x_i"));
        assert!(all_commands_known(r"\mathbb{R}^n \times \mathbb{R}^m"));
        assert!(all_commands_known(r"\triangleq"));
        // Single non-letter escapes: always OK
        assert!(all_commands_known(r"\{x : x \in \mathbb{R}\}"));
        // Paper-specific macros: unknown
        assert!(!all_commands_known(r"\colim_{x\in X}"));
        assert!(!all_commands_known(r"\FinReal(X)"));
        assert!(!all_commands_known(r"\Real(X)\triangleq\colim"));
        assert!(!all_commands_known(r"\Sing"));
    }

    #[test]
    fn mathml_to_tex_mi_sans() {
        // 𝖥𝗂𝗇𝖱𝖾𝖺𝗅 → \mathsf{FinReal}
        let result = parse_math(
            r#"<math><semantics><mi>𝖥𝗂𝗇𝖱𝖾𝖺𝗅</mi><annotation encoding="application/x-tex">\FinReal</annotation></semantics></math>"#,
        );
        assert_eq!(result, r"\mathsf{FinReal}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_mi_bold() {
        // 𝐒𝐞𝐭𝐬 → \mathbf{Sets}
        let result = parse_math(
            r#"<math><semantics><mi>𝐒𝐞𝐭𝐬</mi><annotation encoding="application/x-tex">\mathbf{Sets}</annotation></semantics></math>"#,
        );
        assert_eq!(result, r"\mathbf{Sets}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_mo_operatorname() {
        // colim → \operatorname{colim}
        let result = parse_math(
            r#"<math><semantics><mo>colim</mo><annotation encoding="application/x-tex">\colim</annotation></semantics></math>"#,
        );
        assert_eq!(result, r"\operatorname{colim}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_msub() {
        let result = parse_math(r#"<math><msub><mi>x</mi><mi>n</mi></msub></math>"#);
        assert_eq!(result, "x_{n}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_msup() {
        let result = parse_math(r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#);
        assert_eq!(result, "x^{2}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_mfrac() {
        let result = parse_math(r#"<math><mfrac><mn>1</mn><mi>n</mi></mfrac></math>"#);
        assert_eq!(result, r"\frac{1}{n}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_msubsup() {
        let result =
            parse_math(r#"<math><msubsup><mi mathvariant="normal">Δ</mi><mi>n</mi><mi>a</mi></msubsup></math>"#);
        assert_eq!(result, r"\Delta_{n}^{a}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_mover_accent() {
        // \bar{G}
        let result = parse_math(r#"<math><mover accent="true"><mi>G</mi><mo>¯</mo></mover></math>"#);
        assert_eq!(result, r"\bar{G}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_munderover() {
        // \sum_{i=0}^{n}
        let result = parse_math(
            r#"<math><munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow><mi>n</mi></munderover></math>"#,
        );
        assert_eq!(result, r"\sum_{i=0}^{n}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_invisible_ops_dropped() {
        // ⁡ (function application U+2061) between function and argument → dropped
        let result = parse_math("<math><mrow><mi>log</mi><mo>\u{2061}</mo><mi>x</mi></mrow></math>");
        assert!(!result.contains('\u{2061}'), "invisible op not dropped: {result}");
    }

    #[test]
    fn mathml_to_tex_bold_greek() {
        // 𝚫 (bold Delta, U+1D6AB) → \boldsymbol{\Delta}
        let result = parse_math(
            r#"<math><semantics><mi>𝚫</mi><annotation encoding="application/x-tex">\boldsymbol{\Delta}</annotation></semantics></math>"#,
        );
        assert_eq!(result, r"\boldsymbol{\Delta}", "got: {result}");
    }

    #[test]
    fn mathml_to_tex_munder_sum() {
        // \sum_{a \in A}
        let result = parse_math(
            r#"<math><munder><mo movablelimits="false">∑</mo><mrow><mi>a</mi><mo>∈</mo><mi>A</mi></mrow></munder></math>"#,
        );
        assert_eq!(result, r"\sum_{a\in A}", "got: {result}");
    }

    #[test]
    fn decode_math_alpha_examples() {
        assert_eq!(decode_math_alpha_string("𝖥𝗂𝗇𝖱𝖾𝖺𝗅").as_deref(), Some(r"\mathsf{FinReal}"));
        assert_eq!(decode_math_alpha_string("𝖥𝗂𝗇𝖲𝗂𝗇𝗀").as_deref(), Some(r"\mathsf{FinSing}"));
        assert_eq!(decode_math_alpha_string("𝖱𝖾𝖺𝗅").as_deref(), Some(r"\mathsf{Real}"));
        assert_eq!(decode_math_alpha_string("𝖲𝗂𝗇𝗀").as_deref(), Some(r"\mathsf{Sing}"));
        assert_eq!(decode_math_alpha_string("𝐒𝐞𝐭𝐬").as_deref(), Some(r"\mathbf{Sets}"));
        assert_eq!(decode_math_alpha_string("ℝ").as_deref(), Some(r"\mathbb{R}"));
    }
}
