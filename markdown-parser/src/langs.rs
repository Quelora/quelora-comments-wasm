/*
 * Quelora — quelora-comments-wasm
 * Copyright (C) 2026 Germán Zelaya — https://quelora.org
 * SPDX-License-Identifier: MIT
 *
 * This file is part of Quelora. See the LICENSE file for terms.
 */

//! The languages of the code highlighter (`rich-content.md` §5.2): one table
//! row per language, read by the single-pass lexer of `highlight.rs`.

/// How a string ends and what escapes its closing delimiter.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Esc {
    /// `\` escapes the next character.
    Backslash,
    /// The closing delimiter written twice is part of the string (`''`).
    Double,
    /// Nothing escapes (raw strings).
    None,
}

/// A string form: opening delimiter, closing delimiter, escape rule.
pub struct Quote(pub &'static str, pub &'static str, pub Esc);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Programming languages: comments, strings, numbers, words.
    Code,
    /// HTML and XML: tags, attributes, comments.
    Markup,
    /// Unified diffs: whole lines.
    Diff,
}

/// Keywords and literals compare without case (SQL, PHP, YAML literals).
pub const NOCASE: u32 = 1 << 0;
/// A line comment starts only at the start of a word (Bash, YAML).
pub const WORD_COMMENT: u32 = 1 << 1;
/// `#` as the first character of a line starts a directive line (`meta`).
pub const DIRECTIVE: u32 = 1 << 2;
/// `@name` is an annotation or decorator (`meta`).
pub const AT_META: u32 = 1 << 3;
/// `@name` and `@@name` are variables (Ruby).
pub const AT_VAR: u32 = 1 << 4;
/// `$name` is a variable.
pub const DOLLAR_VAR: u32 = 1 << 5;
/// `:name` is a symbol (`lit`, Ruby).
pub const SYMBOL: u32 = 1 << 6;
/// Rust: `#[…]`, `name!`, raw and byte strings, char literals and lifetimes.
pub const RUST: u32 = 1 << 7;
/// Python string prefixes (`r`, `b`, `f`, `u` and pairs).
pub const PY_PREFIX: u32 = 1 << 8;
/// CSS: `@rule` as `kw`, `#hex` and units as `num`, `-` in words, `!important`.
pub const CSS: u32 = 1 << 9;
/// A string followed by `:` is a key (JSON).
pub const JSON_KEY: u32 = 1 << 10;
/// YAML: `name:` at a line's start as `key`, quotes only at a token's start, `~`.
pub const YAML: u32 = 1 << 11;
/// `<?php`, `<?=` and `?>` as `meta`.
pub const PHP_TAGS: u32 = 1 << 12;
/// `$` is part of a word (JavaScript, TypeScript, Java, Kotlin).
pub const DOLLAR_WORD: u32 = 1 << 13;
/// Bash: `${…}` and `$1`, `$?`, `$#` … as `var`.
pub const BASH: u32 = 1 << 14;

pub struct Lang {
    /// Display name (`data-lang`).
    pub name: &'static str,
    /// Class suffix (`language-…`).
    pub class: &'static str,
    pub mode: Mode,
    pub line_comments: &'static [&'static str],
    pub block_comment: Option<(&'static str, &'static str)>,
    /// Tried in order at the start of a token: longer openers first.
    pub quotes: &'static [Quote],
    /// Space-separated.
    pub keywords: &'static str,
    /// Space-separated.
    pub literals: &'static str,
    pub flags: u32,
}

const C_STYLE: Option<(&str, &str)> = Some(("/*", "*/"));
const SLASHES: &[&str] = &["//"];
const HASH: &[&str] = &["#"];
const NO_COMMENT: &[&str] = &[];

const DQ_SQ: &[Quote] = &[Quote("\"", "\"", Esc::Backslash), Quote("'", "'", Esc::Backslash)];
const JS_QUOTES: &[Quote] = &[
    Quote("\"", "\"", Esc::Backslash),
    Quote("'", "'", Esc::Backslash),
    Quote("`", "`", Esc::Backslash),
];

const JS_KEYWORDS: &str = "await break case catch class const continue debugger default delete do else enum export extends finally for function if implements import in instanceof interface let new of package private protected public return static super switch this throw try typeof var void while with yield async";
const JS_LITERALS: &str = "true false null undefined NaN Infinity";

pub const LANGS: &[Lang] = &[
    Lang {
        name: "Bash",
        class: "bash",
        mode: Mode::Code,
        line_comments: HASH,
        block_comment: None,
        quotes: &[Quote("'", "'", Esc::None), Quote("\"", "\"", Esc::Backslash)],
        keywords: "if then else elif fi case esac for select while until do done in function time coproc",
        literals: "true false",
        flags: WORD_COMMENT | DOLLAR_VAR | BASH,
    },
    Lang {
        name: "C",
        class: "c",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: DQ_SQ,
        keywords: "alignas alignof auto bool break case char const constexpr continue default do double else enum extern float for goto if inline int long register restrict return short signed sizeof static static_assert struct switch thread_local typedef typeof typeof_unqual union unsigned void volatile while _Alignas _Alignof _Atomic _BitInt _Bool _Complex _Decimal128 _Decimal32 _Decimal64 _Generic _Imaginary _Noreturn _Static_assert _Thread_local",
        literals: "true false nullptr NULL",
        flags: DIRECTIVE,
    },
    Lang {
        name: "C++",
        class: "cpp",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: DQ_SQ,
        keywords: "alignas alignof and and_eq asm auto bitand bitor bool break case catch char char8_t char16_t char32_t class co_await co_return co_yield compl concept const const_cast consteval constexpr constinit continue decltype default delete do double dynamic_cast else enum explicit export extern float for friend goto if inline int long mutable namespace new noexcept not not_eq operator or or_eq private protected public register reinterpret_cast requires return short signed sizeof static static_assert static_cast struct switch template this thread_local throw try typedef typeid typename union unsigned using virtual void volatile wchar_t while xor xor_eq",
        literals: "true false nullptr NULL",
        flags: DIRECTIVE,
    },
    Lang {
        name: "C#",
        class: "csharp",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[
            Quote("@\"", "\"", Esc::Double),
            Quote("\"", "\"", Esc::Backslash),
            Quote("'", "'", Esc::Backslash),
        ],
        keywords: "abstract as base bool break byte case catch char checked class const continue decimal default delegate do double else enum event explicit extern finally fixed float for foreach goto if implicit in int interface internal is lock long namespace new object operator out override params private protected public readonly ref return sbyte sealed short sizeof stackalloc static string struct switch this throw try typeof uint ulong unchecked unsafe ushort using virtual void volatile while add alias async await by descending dynamic equals file from get global group init into join let managed nameof nint not notnull nuint on orderby partial record remove required scoped select set unmanaged value var when where with yield",
        literals: "true false null",
        flags: DIRECTIVE,
    },
    // CSS: `css` has block comments only.
    Lang {
        name: "CSS",
        class: "css",
        mode: Mode::Code,
        line_comments: NO_COMMENT,
        block_comment: C_STYLE,
        quotes: DQ_SQ,
        keywords: "",
        literals: "",
        flags: CSS,
    },
    // CSS: `scss` and `less` also have line comments.
    Lang {
        name: "CSS",
        class: "css",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: DQ_SQ,
        keywords: "",
        literals: "",
        flags: CSS,
    },
    Lang {
        name: "Diff",
        class: "diff",
        mode: Mode::Diff,
        line_comments: NO_COMMENT,
        block_comment: None,
        quotes: &[],
        keywords: "",
        literals: "",
        flags: 0,
    },
    Lang {
        name: "Go",
        class: "go",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[
            Quote("\"", "\"", Esc::Backslash),
            Quote("'", "'", Esc::Backslash),
            Quote("`", "`", Esc::None),
        ],
        keywords: "break case chan const continue default defer else fallthrough for func go goto if import interface map package range return select struct switch type var",
        literals: "true false nil iota",
        flags: 0,
    },
    Lang {
        name: "HTML / XML",
        class: "html",
        mode: Mode::Markup,
        line_comments: NO_COMMENT,
        block_comment: None,
        quotes: &[],
        keywords: "",
        literals: "",
        flags: 0,
    },
    Lang {
        name: "Java",
        class: "java",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[
            Quote("\"\"\"", "\"\"\"", Esc::Backslash),
            Quote("\"", "\"", Esc::Backslash),
            Quote("'", "'", Esc::Backslash),
        ],
        keywords: "abstract assert boolean break byte case catch char class const continue default do double else enum exports extends final finally float for goto if implements import instanceof int interface long module native new open opens package permits private protected provides public record requires return sealed short static strictfp super switch synchronized this throw throws to transient transitive try uses var void volatile when while with yield",
        literals: "true false null",
        flags: AT_META | DOLLAR_WORD,
    },
    Lang {
        name: "JavaScript",
        class: "javascript",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: JS_QUOTES,
        keywords: JS_KEYWORDS,
        literals: JS_LITERALS,
        flags: DOLLAR_WORD,
    },
    // JSON: `json` has no comments.
    Lang {
        name: "JSON",
        class: "json",
        mode: Mode::Code,
        line_comments: NO_COMMENT,
        block_comment: None,
        quotes: &[Quote("\"", "\"", Esc::Backslash)],
        keywords: "",
        literals: "true false null",
        flags: JSON_KEY,
    },
    // JSON: `jsonc` has comments.
    Lang {
        name: "JSON",
        class: "json",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[Quote("\"", "\"", Esc::Backslash)],
        keywords: "",
        literals: "true false null",
        flags: JSON_KEY,
    },
    Lang {
        name: "Kotlin",
        class: "kotlin",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[
            Quote("\"\"\"", "\"\"\"", Esc::None),
            Quote("\"", "\"", Esc::Backslash),
            Quote("'", "'", Esc::Backslash),
        ],
        keywords: "as break class continue do else for fun if in interface is object package return super this throw try typealias typeof val var when while by catch constructor delegate dynamic field file finally get import init param property receiver set setparam value where abstract actual annotation companion const crossinline data enum expect external final infix inline inner internal lateinit noinline open operator out override private protected public reified sealed suspend tailrec vararg",
        literals: "true false null",
        flags: AT_META | DOLLAR_WORD,
    },
    Lang {
        name: "PHP",
        class: "php",
        mode: Mode::Code,
        line_comments: &["//", "#"],
        block_comment: C_STYLE,
        quotes: DQ_SQ,
        keywords: "__halt_compiler abstract and array as break callable case catch class clone const continue declare default do echo else elseif empty enddeclare endfor endforeach endif endswitch endwhile enum eval exit extends final finally fn for foreach function global goto if implements include include_once instanceof insteadof interface isset list match namespace new or print private protected public readonly require require_once return static switch throw trait try unset use var while xor yield",
        literals: "true false null",
        flags: NOCASE | DOLLAR_VAR | PHP_TAGS,
    },
    Lang {
        name: "Python",
        class: "python",
        mode: Mode::Code,
        line_comments: HASH,
        block_comment: None,
        quotes: &[
            Quote("'''", "'''", Esc::Backslash),
            Quote("\"\"\"", "\"\"\"", Esc::Backslash),
            Quote("'", "'", Esc::Backslash),
            Quote("\"", "\"", Esc::Backslash),
        ],
        keywords: "and as assert async await break case class continue def del elif else except finally for from global if import in is lambda match nonlocal not or pass raise return try type while with yield",
        literals: "None True False",
        flags: AT_META | PY_PREFIX,
    },
    Lang {
        name: "Ruby",
        class: "ruby",
        mode: Mode::Code,
        line_comments: HASH,
        block_comment: None,
        quotes: DQ_SQ,
        keywords: "__ENCODING__ __LINE__ __FILE__ BEGIN END alias and begin break case class def defined do else elsif end ensure for if in module next not or redo rescue retry return self super then undef unless until when while yield",
        literals: "true false nil",
        flags: AT_VAR | DOLLAR_VAR | SYMBOL,
    },
    Lang {
        name: "Rust",
        class: "rust",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[Quote("\"", "\"", Esc::Backslash)],
        keywords: "as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while abstract become box do final gen macro override priv try typeof unsized virtual yield",
        literals: "true false",
        flags: RUST,
    },
    Lang {
        name: "SQL",
        class: "sql",
        mode: Mode::Code,
        line_comments: &["--"],
        block_comment: C_STYLE,
        quotes: &[Quote("'", "'", Esc::Double), Quote("\"", "\"", Esc::Double)],
        keywords: "add all alter and any as asc begin between by case cast check column commit constraint create cross database default delete desc distinct drop else end except exists foreign from full function grant group having if in index inner insert intersect into is join key left like limit not offset on or order outer over partition primary procedure references replace returning revoke right rollback select set table then to transaction trigger truncate union unique update using values view when where window with bigint boolean char date decimal float int integer numeric real smallint text timestamp varchar",
        literals: "true false null",
        flags: NOCASE,
    },
    Lang {
        name: "Swift",
        class: "swift",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: &[Quote("\"\"\"", "\"\"\"", Esc::Backslash), Quote("\"", "\"", Esc::Backslash)],
        keywords: "associatedtype class deinit enum extension fileprivate func import init inout internal let open operator private precedencegroup protocol public rethrows static struct subscript typealias var break case catch continue default defer do else fallthrough for guard if in repeat return throw switch where while Any as await is super self Self throws try async actor some any convenience dynamic final indirect lazy mutating nonisolated nonmutating optional override required unowned weak willSet didSet get set",
        literals: "true false nil",
        flags: AT_META,
    },
    Lang {
        name: "TypeScript",
        class: "typescript",
        mode: Mode::Code,
        line_comments: SLASHES,
        block_comment: C_STYLE,
        quotes: JS_QUOTES,
        keywords: "await break case catch class const continue debugger default delete do else enum export extends finally for function if implements import in instanceof interface let new of package private protected public return static super switch this throw try typeof var void while with yield async abstract accessor any as asserts bigint boolean declare infer is keyof module namespace never number object override readonly satisfies string symbol type unique unknown",
        literals: JS_LITERALS,
        flags: DOLLAR_WORD,
    },
    Lang {
        name: "YAML",
        class: "yaml",
        mode: Mode::Code,
        line_comments: HASH,
        block_comment: None,
        quotes: &[Quote("'", "'", Esc::Double), Quote("\"", "\"", Esc::Backslash)],
        keywords: "",
        literals: "true false yes no null",
        flags: NOCASE | WORD_COMMENT | YAML,
    },
];

/// Info strings (§5.2) and the row of `LANGS` they select.
const ALIASES: &[(&str, usize)] = &[
    ("bash", 0), ("sh", 0), ("shell", 0), ("zsh", 0),
    ("c", 1), ("h", 1),
    ("cpp", 2), ("c++", 2), ("cc", 2), ("cxx", 2), ("hpp", 2),
    ("cs", 3), ("csharp", 3), ("c#", 3),
    ("css", 4), ("scss", 5), ("less", 5),
    ("diff", 6), ("patch", 6),
    ("go", 7), ("golang", 7),
    ("html", 8), ("xml", 8), ("svg", 8),
    ("java", 9),
    ("js", 10), ("javascript", 10), ("jsx", 10), ("mjs", 10), ("cjs", 10),
    ("json", 11), ("jsonc", 12),
    ("kt", 13), ("kotlin", 13), ("kts", 13),
    ("php", 14),
    ("py", 15), ("python", 15), ("python3", 15),
    ("rb", 16), ("ruby", 16),
    ("rs", 17), ("rust", 17),
    ("sql", 18), ("mysql", 18), ("postgresql", 18), ("postgres", 18), ("sqlite", 18),
    ("swift", 19),
    ("ts", 20), ("typescript", 20), ("tsx", 20), ("mts", 20),
    ("yaml", 21), ("yml", 21),
];

/// The language of a fence's info string: the text up to the first space or
/// `{`, lower-cased (§5.2).
pub fn lookup(info: &str) -> Option<&'static Lang> {
    let word = info
        .split(|c: char| c.is_whitespace() || c == '{')
        .next()
        .unwrap_or("");
    if word.is_empty() || word.len() > 12 {
        return None;
    }
    let word = word.to_ascii_lowercase();
    ALIASES
        .iter()
        .find(|(alias, _)| *alias == word)
        .map(|&(_, i)| &LANGS[i])
}

#[cfg(test)]
pub fn aliases() -> &'static [(&'static str, usize)] {
    ALIASES
}
