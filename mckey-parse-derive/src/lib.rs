//! `#[derive(Parse)]` — Layer 2 sugar over [`mckey_lib::parse::layer2`].
//!
//! ```text
//! template ::= (literal | field | '~' | '~~')*
//! field    ::= '{' name (':' spec)? '}'
//! spec     ::= 'hws' | 'line' | 'blocks' | 'glued' | 'comma' | quoted | exact
//! escape   ::= '{{' | '}}'
//! ```
//!
//! `{name?}`, `{_}`, and `#chars`/`#dirs` are not in this language (Scala v1).

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::ParseStream;
use syn::{
    Attribute, Data, DataEnum, DataStruct, DeriveInput, Fields, Ident, LitBool, LitStr,
    Result as SynResult, Token, Type, Variant, parse_macro_input,
};

#[proc_macro_derive(Parse, attributes(format, delimited))]
pub fn derive_parse(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(input) {
        Ok(ts) => ts.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

fn expand(input: DeriveInput) -> SynResult<TokenStream2> {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    match &input.data {
        Data::Struct(DataStruct { fields, .. }) => {
            let field_info = field_info(fields);
            let fmt = match format_attr(&input.attrs)? {
                Some(a) => a,
                None => FormatAttr {
                    template: default_format(fields).ok_or_else(|| {
                        syn::Error::new_spanned(
                            name,
                            "#[derive(Parse)] on a struct requires #[format(\"...\")] \
                             (a single-field struct may omit it)",
                        )
                    })?,
                    margin: false,
                },
            };

            let parse_body = match fields {
                Fields::Named(_) => expand_named(&fmt, &field_info, name)?,
                Fields::Unnamed(_) => expand_tuple(&fmt, &field_info, name)?,
                Fields::Unit => {
                    return Err(syn::Error::new_spanned(
                        name,
                        "unit struct Parse is not supported; use a unit enum variant",
                    ));
                }
            };

            Ok(quote! {
                impl #impl_generics ::mckey_lib::parse::Parse for #name #ty_generics #where_clause {
                    fn parse_from(
                        __c: &mut ::mckey_lib::parse::Cursor<'_>,
                    ) -> ::std::result::Result<Self, ::mckey_lib::parse::ParseError> {
                        #parse_body
                    }
                }
            })
        }
        Data::Enum(DataEnum { variants, .. }) => {
            let parse_body = expand_enum(name, variants)?;
            Ok(quote! {
                impl #impl_generics ::mckey_lib::parse::Parse for #name #ty_generics #where_clause {
                    fn parse_from(
                        __c: &mut ::mckey_lib::parse::Cursor<'_>,
                    ) -> ::std::result::Result<Self, ::mckey_lib::parse::ParseError> {
                        #parse_body
                    }
                }
            })
        }
        Data::Union(_) => Err(syn::Error::new_spanned(
            name,
            "Parse cannot be derived for unions",
        )),
    }
}

struct FieldInfo {
    ident: Ident,
    ty: Type,
    delimited: bool,
}

fn field_is_delimited(f: &syn::Field) -> bool {
    f.attrs.iter().any(|a| a.path().is_ident("delimited"))
}

fn field_info(fields: &Fields) -> Vec<FieldInfo> {
    match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .map(|f| FieldInfo {
                ident: f.ident.clone().unwrap(),
                ty: f.ty.clone(),
                delimited: field_is_delimited(f),
            })
            .collect(),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .map(|(i, f)| FieldInfo {
                ident: format_ident!("f{i}"),
                ty: f.ty.clone(),
                delimited: field_is_delimited(f),
            })
            .collect(),
        Fields::Unit => Vec::new(),
    }
}

fn default_format(fields: &Fields) -> Option<String> {
    match fields {
        Fields::Named(named) if named.named.len() == 1 => {
            let name = named.named[0].ident.as_ref()?;
            Some(format!("{{{name}}}"))
        }
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => Some("{0}".into()),
        _ => None,
    }
}

struct FormatAttr {
    template: String,
    margin: bool,
}

fn format_attr(attrs: &[Attribute]) -> SynResult<Option<FormatAttr>> {
    let mut found = None;
    for attr in attrs {
        if attr.path().is_ident("format") {
            if found.is_some() {
                return Err(syn::Error::new_spanned(attr, "duplicate #[format]"));
            }
            found = Some(attr.parse_args_with(parse_format_args)?);
        }
    }
    Ok(found)
}

fn parse_format_args(input: ParseStream) -> SynResult<FormatAttr> {
    let mut template = None;
    let mut margin = false;
    while !input.is_empty() {
        if input.peek(LitStr) {
            let lit: LitStr = input.parse()?;
            if template.is_some() {
                return Err(input.error("duplicate format template string"));
            }
            template = Some(lit.value());
        } else if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            if ident == "margin" {
                input.parse::<Token![=]>()?;
                let v: LitBool = input.parse()?;
                margin = v.value();
            } else {
                return Err(syn::Error::new_spanned(ident, "unknown format argument"));
            }
        } else {
            return Err(input.error("expected format string or margin = bool"));
        }
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
    }
    let template = template.ok_or_else(|| input.error("#[format] requires a template string"))?;
    Ok(FormatAttr { template, margin })
}

#[derive(Debug, Clone)]
enum Item {
    Lit(String),
    SoftWs,
    Field { name: String, spec: Option<String> },
}

fn normalize_template(raw: &str, margin: bool) -> SynResult<String> {
    let lf = if raw.contains('\r') {
        raw.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        raw.to_string()
    };
    let s = if margin {
        let has_marker = lf.lines().any(|l| l.trim_start().starts_with('|'));
        if !has_marker {
            return Err(syn::Error::new(
                proc_macro2::Span::call_site(),
                "margin = true requires a | margin marker on at least one line",
            ));
        }
        strip_margin(&lf)
    } else {
        lf
    };
    let t = s.strip_prefix('\n').unwrap_or(s.as_str());
    let t = t.strip_suffix('\n').unwrap_or(t);
    Ok(t.to_string())
}

fn strip_margin(s: &str) -> String {
    let ends_nl = s.ends_with('\n');
    let mut out = String::new();
    for (i, line) in s.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix('|') {
            out.push_str(rest);
        } else {
            out.push_str(line);
        }
    }
    if ends_nl {
        out.push('\n');
    }
    out
}

#[cfg(test)]
fn parse_template(fmt0: &str) -> SynResult<Vec<Item>> {
    parse_template_margin(fmt0, false)
}

fn parse_template_margin(fmt0: &str, margin: bool) -> SynResult<Vec<Item>> {
    let fmt = normalize_template(fmt0, margin)?;
    let chars: Vec<char> = fmt.chars().collect();
    let mut items = Vec::new();
    let mut lit = String::new();
    let mut i = 0usize;

    fn flush_lit(items: &mut Vec<Item>, lit: &mut String) {
        if !lit.is_empty() {
            items.push(Item::Lit(std::mem::take(lit)));
        }
    }

    while i < chars.len() {
        match chars[i] {
            '~' if i + 1 < chars.len() && chars[i + 1] == '~' => {
                lit.push('~');
                i += 2;
            }
            '~' => {
                flush_lit(&mut items, &mut lit);
                items.push(Item::SoftWs);
                i += 1;
            }
            '{' if i + 1 < chars.len() && chars[i + 1] == '{' => {
                lit.push('{');
                i += 2;
            }
            '}' if i + 1 < chars.len() && chars[i + 1] == '}' => {
                lit.push('}');
                i += 2;
            }
            '{' => {
                flush_lit(&mut items, &mut lit);
                i += 1;
                let close = scan_field_close(&chars, i)?;
                let inside: String = chars[i..close].iter().collect();
                i = close + 1;
                match parse_field_inside(&inside) {
                    Ok(item) => items.push(item),
                    Err(msg) => {
                        return Err(syn::Error::new(proc_macro2::Span::call_site(), msg));
                    }
                }
            }
            '}' => {
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    "unmatched '}' in format template (use '}}' for a literal brace)",
                ));
            }
            ch => {
                lit.push(ch);
                i += 1;
            }
        }
    }
    flush_lit(&mut items, &mut lit);
    Ok(items)
}

/// Index of the `}` that closes a `{...}` field starting at `from`.
/// Quotes and backslash escapes inside the field are respected so a spec
/// like `'}'` is not treated as the closer.
fn scan_field_close(chars: &[char], from: usize) -> SynResult<usize> {
    let mut i = from;
    let mut depth = 1usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while i < chars.len() && depth > 0 {
        let ch = chars[i];
        if quote.is_some() {
            if escaped {
                escaped = false;
                i += 1;
            } else if ch == '\\' {
                escaped = true;
                i += 1;
            } else if Some(ch) == quote {
                quote = None;
                i += 1;
            } else {
                i += 1;
            }
        } else {
            match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    i += 1;
                }
                '{' => {
                    depth += 1;
                    i += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth > 0 {
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }
    }
    if quote.is_some() {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "unclosed quote in format field",
        ));
    }
    if depth != 0 {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "unclosed '{...}' in format template",
        ));
    }
    Ok(i)
}

fn parse_field_inside(inside0: &str) -> Result<Item, String> {
    if inside0.trim().is_empty() {
        return Err("empty {} in format template".into());
    }

    let colon = inside0.find(':');
    let (head_raw, spec) = if let Some(idx) = colon {
        let spec_raw = &inside0[idx + 1..];
        validate_spec(spec_raw)?;
        (inside0[..idx].to_string(), Some(spec_raw.to_string()))
    } else {
        (inside0.to_string(), None)
    };

    let head = head_raw.trim();
    if head == "_" {
        return Err("{_} is not in v1 — drop junk with a Word field or a combinator".into());
    }
    if head.ends_with('?') {
        return Err(
            "optional fields ({name?}) are not supported; use Parser::opt at Layer 3".into(),
        );
    }
    if head.contains('#') {
        return Err(
            "#chars/#dirs are not in v1 — use :glued for packed tokens (dirs, chars)".into(),
        );
    }
    if head.is_empty() {
        return Err("empty field name in {}".into());
    }
    Ok(Item::Field {
        name: head.to_string(),
        spec,
    })
}

/// Compile-time check of `{field:spec}` (mirrors `SepSpec::parse_spec`).
fn validate_spec(raw: &str) -> Result<(), String> {
    if raw.is_empty() {
        return Err(
            "empty separator after ':' (use :glued, :hws, :line, :blocks, :comma, or a literal)"
                .into(),
        );
    }
    let first = raw.chars().next().unwrap();
    if first == '\'' || first == '"' {
        read_quoted(raw, first).map(|_| ())
    } else {
        match raw {
            "hws" | "line" | "blocks" | "glued" | "comma" => Ok(()),
            "ws" | "nl" | "lines" | "blank" => Err(format!(
                "'{raw}' is not a separator spec; use :hws, :line, :blocks, :glued, :comma, or a quoted/exact literal"
            )),
            _ => Ok(()),
        }
    }
}

fn read_quoted(raw: &str, q: char) -> Result<String, String> {
    let mut chars = raw.chars();
    chars.next();
    let mut sb = String::new();
    let mut closed = false;
    while let Some(c) = chars.next() {
        if c == q {
            closed = true;
            break;
        }
        if c == '\\' {
            match chars.next() {
                Some('n') => sb.push('\n'),
                Some('t') => sb.push('\t'),
                Some('\\') => sb.push('\\'),
                Some(n) if n == q => sb.push(n),
                Some('r') => {
                    return Err(
                        "\\r separator is unavailable because input newlines are normalized to \\n"
                            .into(),
                    );
                }
                Some(n) => {
                    return Err(format!(
                        "unknown escape '\\{n}' in quoted separator (use \\n, \\t, \\\\)"
                    ));
                }
                None => return Err(format!("unclosed {q}-quoted separator")),
            }
        } else {
            sb.push(c);
        }
    }
    if !closed {
        return Err(format!("unclosed {q}-quoted separator"));
    }
    let rest: String = chars.collect();
    if !rest.is_empty() {
        return Err(format!("trailing junk after separator: '{rest}'"));
    }
    if sb.is_empty() {
        return Err("empty quoted separator (use :glued)".into());
    }
    Ok(sb)
}

fn validate_names(items: &[Item], known: &std::collections::HashSet<String>) -> SynResult<()> {
    let mut used: Vec<String> = Vec::new();
    for it in items {
        if let Item::Field { name, .. } = it {
            if name == "_" {
                continue;
            }
            used.push(name.clone());
            if !known.contains(name) {
                let mut avail: Vec<_> = known.iter().cloned().collect();
                avail.sort();
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    format!("format field `{name}` is not a struct field; available: {avail:?}"),
                ));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut dups = Vec::new();
    for n in &used {
        if !seen.insert(n) {
            dups.push(n.clone());
        }
    }
    if !dups.is_empty() {
        dups.sort();
        dups.dedup();
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            format!("format binds field(s) more than once: {dups:?}"),
        ));
    }
    let used_set: std::collections::HashSet<_> = used.into_iter().collect();
    let mut missing: Vec<_> = known.difference(&used_set).cloned().collect();
    if !missing.is_empty() {
        missing.sort();
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            format!("format must bind all fields; missing: {missing:?}"),
        ));
    }
    Ok(())
}

fn next_lit(items: &[Item], i: usize) -> Option<&str> {
    match items.get(i + 1) {
        Some(Item::Lit(s)) if !s.is_empty() => Some(s.as_str()),
        _ => None,
    }
}

fn path_last_ident(ty: &Type) -> Option<&Ident> {
    match ty {
        Type::Path(p) => p.path.segments.last().map(|s| &s.ident),
        Type::Group(g) => path_last_ident(&g.elem),
        Type::Paren(p) => path_last_ident(&p.elem),
        _ => None,
    }
}

/// Bounded leaves stop on their own; they are not sliced to the next literal.
/// Boundedness is SelfDelimited (hardcoded names + `#[delimited]`), not Parse.
/// `bool` is **not** self-delimited.
fn is_bounded_leaf(info: &FieldInfo) -> bool {
    if info.delimited {
        return true;
    }
    let Some(id) = path_last_ident(&info.ty) else {
        return false;
    };
    matches!(
        id.to_string().as_str(),
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "f32"
            | "f64"
            | "char"
            | "Digits"
            | "Bits"
            | "Dir"
            | "Pos"
    )
}

fn is_numeric_self_delimited(ty: &Type) -> bool {
    let Some(id) = path_last_ident(ty) else {
        return false;
    };
    matches!(
        id.to_string().as_str(),
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "f32"
            | "f64"
            | "Digits"
            | "Bits"
    )
}

fn is_collection_type(ty: &Type) -> bool {
    let Some(id) = path_last_ident(ty) else {
        return false;
    };
    matches!(
        id.to_string().as_str(),
        "Vec" | "HashSet" | "Lines" | "Blocks" | "Sep" | "LineSet"
    )
}

fn is_solo_collection_template(
    items: &[Item],
    field_map: &std::collections::HashMap<String, &FieldInfo>,
) -> bool {
    match items {
        [Item::Field { name, spec: None }] => field_map
            .get(name)
            .map(|f| is_collection_type(&f.ty))
            .unwrap_or(false),
        _ => false,
    }
}

fn validate_collection_specs(
    items: &[Item],
    field_map: &std::collections::HashMap<String, &FieldInfo>,
) -> SynResult<()> {
    let solo = is_solo_collection_template(items, field_map);
    for it in items {
        if let Item::Field { name, spec: None } = it {
            if let Some(info) = field_map.get(name)
                && is_collection_type(&info.ty)
                && !solo
            {
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    format!(
                        "collection field '{name}' needs an explicit :spec (:line, :blocks, :hws, :glued, :comma, or a literal); the Layer 1 separator ladder is not used inside #[format]"
                    ),
                ));
            }
        }
        if let Item::Field {
            name,
            spec: Some(_),
        } = it
            && let Some(info) = field_map.get(name)
            && !is_collection_type(&info.ty)
        {
            return Err(syn::Error::new(
                proc_macro2::Span::call_site(),
                format!("field '{name}' uses :separator but is not Vec/HashSet/Lines/Blocks/Sep"),
            ));
        }
    }
    Ok(())
}

fn validate_unbounded_boundaries(
    items: &[Item],
    field_map: &std::collections::HashMap<String, &FieldInfo>,
    type_name: &str,
) -> SynResult<()> {
    for (i, it) in items.iter().enumerate() {
        let Item::Field { name, spec } = it else {
            continue;
        };
        let Some(info) = field_map.get(name) else {
            continue;
        };
        if spec.is_none() && is_bounded_leaf(info) {
            continue;
        }
        match items.get(i + 1) {
            None => {}
            Some(Item::Lit(t)) if !t.is_empty() => {}
            Some(Item::Lit(_)) => {
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    format!(
                        "#[format] for {type_name}: unbounded field '{name}' must be followed by a non-empty literal boundary"
                    ),
                ));
            }
            Some(Item::SoftWs) => {
                let extra = if is_collection_type(&info.ty) {
                    ", or use :glued"
                } else {
                    ", or use a Layer-3 parser"
                };
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    format!(
                        "#[format] for {type_name}: unbounded field '{name}' must be followed by a non-empty literal, not ~ (move optional whitespace after a mandatory literal{extra})"
                    ),
                ));
            }
            Some(Item::Field { name: other, .. }) => {
                return Err(syn::Error::new(
                    proc_macro2::Span::call_site(),
                    format!(
                        "#[format] for {type_name}: unbounded field '{name}' must be followed by a non-empty literal boundary (next is {{{other}}})"
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn warn_adjacent_numeric(
    items: &[Item],
    field_map: &std::collections::HashMap<String, &FieldInfo>,
    type_name: &str,
) {
    let mut pending: Option<(&str, &Type)> = None;
    for it in items {
        match it {
            Item::SoftWs => {}
            Item::Lit(t) if t.is_empty() => {}
            Item::Lit(_) => pending = None,
            Item::Field { name, .. } => {
                let Some(info) = field_map.get(name) else {
                    pending = None;
                    continue;
                };
                if let Some((prev, prev_ty)) = pending
                    && is_numeric_self_delimited(prev_ty)
                    && is_numeric_self_delimited(&info.ty)
                {
                    eprintln!(
                        "warning: #[format] for {type_name}: field '{prev}' is adjacent to '{name}'; \
                         \"12\" is consumed by '{prev}'. Put a literal between them ({{{prev}}},{{{name}}})"
                    );
                }
                pending = Some((name.as_str(), &info.ty));
            }
        }
    }
}

fn bind_field(ident: &Ident, field_name: &str, inner: TokenStream2) -> TokenStream2 {
    quote! {
        let #ident = ::mckey_lib::parse::layer2::field(
            #field_name,
            #inner,
        )
        .run(__c)?;
    }
}

/// Emit Layer-2 parse statements.
fn emit_parse(
    items: &[Item],
    field_map: &std::collections::HashMap<String, &FieldInfo>,
) -> SynResult<Vec<TokenStream2>> {
    let mut stmts = Vec::new();
    let mut i = 0usize;
    while i < items.len() {
        match &items[i] {
            Item::Lit(lit) => {
                let lit = lit.clone();
                stmts.push(quote! {
                    ::mckey_lib::parse::layer2::lit(#lit)
                        .run(__c)?;
                });
                i += 1;
            }
            Item::SoftWs => {
                stmts.push(quote! {
                    ::mckey_lib::parse::layer2::soft_ws()
                        .run(__c)?;
                });
                i += 1;
            }
            Item::Field { name: fname, spec } => {
                let info = field_map.get(fname).copied().ok_or_else(|| {
                    syn::Error::new(
                        proc_macro2::Span::call_site(),
                        format!("unknown field `{fname}` in format template"),
                    )
                })?;
                let ident = &info.ident;
                let ty = &info.ty;
                let field_name = fname.as_str();
                let stop = next_lit(items, i);
                let isolate = stop.is_some() && (spec.is_some() || !is_bounded_leaf(info));

                if let Some(sep) = spec {
                    let sep = sep.clone();
                    if isolate {
                        let next_lit = stop.unwrap().to_string();
                        let inner = quote! {
                            ::mckey_lib::parse::layer2::sep_until::<#ty>(#sep, #next_lit)
                        };
                        stmts.push(bind_field(ident, field_name, inner));
                        i += 2;
                    } else {
                        let inner = quote! {
                            ::mckey_lib::parse::layer2::sep_rest::<#ty>(#sep)
                        };
                        stmts.push(bind_field(ident, field_name, inner));
                        i += 1;
                    }
                } else if isolate {
                    let next_lit = stop.unwrap().to_string();
                    let inner = quote! {
                        ::mckey_lib::parse::layer2::value_until::<#ty>(#next_lit)
                    };
                    stmts.push(bind_field(ident, field_name, inner));
                    i += 2;
                } else {
                    let inner = quote! { ::mckey_lib::parse::layer2::value::<#ty>() };
                    stmts.push(bind_field(ident, field_name, inner));
                    i += 1;
                }
            }
        }
    }
    Ok(stmts)
}

fn expand_named(
    fmt: &FormatAttr,
    fields: &[FieldInfo],
    type_name: &Ident,
) -> SynResult<TokenStream2> {
    let items = parse_template_margin(&fmt.template, fmt.margin)?;
    let known: std::collections::HashSet<String> =
        fields.iter().map(|f| f.ident.to_string()).collect();
    validate_names(&items, &known)?;

    let field_map: std::collections::HashMap<String, &FieldInfo> =
        fields.iter().map(|f| (f.ident.to_string(), f)).collect();
    validate_collection_specs(&items, &field_map)?;
    let tn = type_name.to_string();
    validate_unbounded_boundaries(&items, &field_map, &tn)?;
    warn_adjacent_numeric(&items, &field_map, &tn);

    let parse_stmts = emit_parse(&items, &field_map)?;
    let ids: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    Ok(quote! {
        use ::mckey_lib::parse::layer2::Combinator as _;
        #(#parse_stmts)*
        ::std::result::Result::Ok(Self { #(#ids),* })
    })
}

fn expand_tuple(
    fmt: &FormatAttr,
    fields: &[FieldInfo],
    type_name: &Ident,
) -> SynResult<TokenStream2> {
    let mut fmt2 = fmt.template.clone();
    for i in (0..fields.len()).rev() {
        fmt2 = fmt2.replace(&format!("{{{i}#"), &format!("{{f{i}#"));
        fmt2 = fmt2.replace(&format!("{{{i}:"), &format!("{{f{i}:"));
        fmt2 = fmt2.replace(&format!("{{{i}?"), &format!("{{f{i}?"));
        fmt2 = fmt2.replace(&format!("{{{i}}}"), &format!("{{f{i}}}"));
    }

    let items = parse_template_margin(&fmt2, fmt.margin)?;
    let known: std::collections::HashSet<String> =
        fields.iter().map(|f| f.ident.to_string()).collect();
    validate_names(&items, &known)?;

    let field_map: std::collections::HashMap<String, &FieldInfo> =
        fields.iter().map(|f| (f.ident.to_string(), f)).collect();
    validate_collection_specs(&items, &field_map)?;
    let tn = type_name.to_string();
    validate_unbounded_boundaries(&items, &field_map, &tn)?;
    warn_adjacent_numeric(&items, &field_map, &tn);

    let parse_stmts = emit_parse(&items, &field_map)?;
    let ids: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    Ok(quote! {
        use ::mckey_lib::parse::layer2::Combinator as _;
        #(#parse_stmts)*
        ::std::result::Result::Ok(Self( #(#ids),* ))
    })
}

fn variant_ctor(enum_name: &Ident, variant: &Variant, fields: &[FieldInfo]) -> TokenStream2 {
    let vname = &variant.ident;
    let ids: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    match &variant.fields {
        Fields::Named(_) => quote! { #enum_name::#vname { #(#ids),* } },
        Fields::Unnamed(_) => quote! { #enum_name::#vname( #(#ids),* ) },
        Fields::Unit => quote! { #enum_name::#vname },
    }
}

fn expand_enum(
    name: &Ident,
    variants: &syn::punctuated::Punctuated<Variant, syn::token::Comma>,
) -> SynResult<TokenStream2> {
    let mut tries = Vec::new();
    for v in variants {
        tries.push(emit_variant_try(name, v)?);
    }
    let expected = variants
        .iter()
        .map(|v| v.ident.to_string())
        .collect::<Vec<_>>()
        .join(" | ");

    warn_prefix_conflicts(&name.to_string(), variants);

    Ok(quote! {
        use ::mckey_lib::parse::layer2::Combinator as _;
        let __mark = __c.absolute_pos();
        let mut __best_error: ::std::option::Option<::mckey_lib::parse::ParseError> = ::std::option::Option::None;
        let mut __committed_to = __mark;
        #(#tries)*
        if let ::std::option::Option::Some(__e) = __best_error {
            if __committed_to > __mark || __e.offset > __mark {
                __c.restore(__committed_to);
                return ::std::result::Result::Err(__e);
            }
        }
        __c.restore(__mark);
        ::std::result::Result::Err(__c.error(::std::format!("expected {}", #expected)))
    })
}

fn warn_prefix_conflicts(
    enum_name: &str,
    variants: &syn::punctuated::Punctuated<Variant, syn::token::Comma>,
) {
    let mut leads: Vec<(String, String, String)> = Vec::new();
    for v in variants {
        let Ok(Some(ann)) = format_attr(&v.attrs) else {
            continue;
        };
        let Ok(items) = parse_template_margin(&ann.template, ann.margin) else {
            continue;
        };
        if !items.iter().all(|it| !matches!(it, Item::Field { .. })) {
            continue;
        }
        let mut lead = String::new();
        for it in &items {
            match it {
                Item::Lit(t) => lead.push_str(t),
                Item::SoftWs | Item::Field { .. } => break,
            }
        }
        leads.push((v.ident.to_string(), ann.template, lead));
    }
    for i in 0..leads.len() {
        for j in (i + 1)..leads.len() {
            let (ni, fi, li) = &leads[i];
            let (nj, fj, lj) = &leads[j];
            if !li.is_empty() && lj.starts_with(li.as_str()) {
                eprintln!(
                    "warning: enum '{enum_name}' — case '{ni}' (#[format(\"{fi}\")]) is a prefix of '{nj}' (#[format(\"{fj}\")]); \
                     '{nj}' may be shadowed — put the longer case first"
                );
            }
        }
    }
}

fn record_enum_failure() -> TokenStream2 {
    quote! {
        let __consumed_to = __c.absolute_pos();
        if __consumed_to > __committed_to {
            __committed_to = __consumed_to;
        }
        __best_error = ::std::option::Option::Some(match __best_error.take() {
            ::std::option::Option::None => __e,
            ::std::option::Option::Some(__cur) => {
                ::mckey_lib::parse::ParseError::merge(__cur, __e)
            }
        });
    }
}

fn emit_variant_try(enum_name: &Ident, variant: &Variant) -> SynResult<TokenStream2> {
    let vname = &variant.ident;
    let record = record_enum_failure();
    match &variant.fields {
        Fields::Unit => {
            if let Some(fmt) = format_attr(&variant.attrs)? {
                let items = parse_template_margin(&fmt.template, fmt.margin)?;
                let fields = items.iter().filter_map(|it| match it {
                    Item::Field { name, .. } => Some(name.clone()),
                    _ => None,
                });
                if fields.clone().next().is_some() {
                    let names: Vec<_> = fields.collect();
                    return Err(syn::Error::new_spanned(
                        &variant.ident,
                        format!(
                            "enum singleton '{vname}' #[format] cannot bind fields ({}); use a product case",
                            names.join(", ")
                        ),
                    ));
                }
                let has_mandatory = items
                    .iter()
                    .any(|it| matches!(it, Item::Lit(t) if !t.is_empty()));
                if !has_mandatory {
                    return Err(syn::Error::new_spanned(
                        &variant.ident,
                        format!(
                            "enum singleton '{vname}' #[format] must consume at least one literal character"
                        ),
                    ));
                }
                let parse_stmts = emit_parse(&items, &std::collections::HashMap::new())?;
                Ok(quote! {
                    {
                        __c.restore(__mark);
                        match (|| -> ::std::result::Result<(), ::mckey_lib::parse::ParseError> {
                            use ::mckey_lib::parse::layer2::Combinator as _;
                            #(#parse_stmts)*
                            ::std::result::Result::Ok(())
                        })() {
                            ::std::result::Result::Ok(()) => {
                                return ::std::result::Result::Ok(#enum_name::#vname);
                            }
                            ::std::result::Result::Err(__e) => {
                                #record
                            }
                        }
                    }
                })
            } else {
                let lit = vname.to_string();
                Ok(quote! {
                    {
                        __c.restore(__mark);
                        match __c.take_word_here() {
                            ::std::result::Result::Ok(__w)
                                if __w.eq_ignore_ascii_case(#lit) =>
                            {
                                return ::std::result::Result::Ok(#enum_name::#vname);
                            }
                            ::std::result::Result::Ok(_) => {
                                __c.restore(__mark);
                                let __e = __c.error(::std::format!("expected {}", #lit));
                                #record
                            }
                            ::std::result::Result::Err(__e) => {
                                __c.restore(__mark);
                                #record
                            }
                        }
                    }
                })
            }
        }
        Fields::Named(n) if n.named.is_empty() => Err(syn::Error::new_spanned(
            &variant.ident,
            format!(
                "Cannot materialize enum singleton '{vname}'. Use `{vname}`, not `{vname} {{ }}`."
            ),
        )),
        Fields::Unnamed(u) if u.unnamed.is_empty() => Err(syn::Error::new_spanned(
            &variant.ident,
            format!("Cannot materialize enum singleton '{vname}'. Use `{vname}`, not `{vname}()`."),
        )),
        Fields::Named(_) | Fields::Unnamed(_) => {
            let fmt = format_attr(&variant.attrs)?.ok_or_else(|| {
                syn::Error::new_spanned(
                    &variant.ident,
                    "product enum variants require #[format(\"...\")]",
                )
            })?;
            let infos = field_info(&variant.fields);
            let ctor = variant_ctor(enum_name, variant, &infos);
            let items_fmt = match &variant.fields {
                Fields::Named(_) => fmt.template.clone(),
                Fields::Unnamed(_) => {
                    let mut fmt2 = fmt.template.clone();
                    for i in (0..infos.len()).rev() {
                        fmt2 = fmt2.replace(&format!("{{{i}#"), &format!("{{f{i}#"));
                        fmt2 = fmt2.replace(&format!("{{{i}:"), &format!("{{f{i}:"));
                        fmt2 = fmt2.replace(&format!("{{{i}?"), &format!("{{f{i}?"));
                        fmt2 = fmt2.replace(&format!("{{{i}}}"), &format!("{{f{i}}}"));
                    }
                    fmt2
                }
                Fields::Unit => fmt.template.clone(),
            };
            let items = parse_template_margin(&items_fmt, fmt.margin)?;
            let known: std::collections::HashSet<String> =
                infos.iter().map(|f| f.ident.to_string()).collect();
            validate_names(&items, &known)?;
            let field_map: std::collections::HashMap<String, &FieldInfo> =
                infos.iter().map(|f| (f.ident.to_string(), f)).collect();
            validate_collection_specs(&items, &field_map)?;
            let tn = format!("{}::{vname}", enum_name);
            validate_unbounded_boundaries(&items, &field_map, &tn)?;
            warn_adjacent_numeric(&items, &field_map, &tn);
            let parse_stmts = emit_parse(&items, &field_map)?;
            Ok(quote! {
                {
                    __c.restore(__mark);
                    match (|| -> ::std::result::Result<_, ::mckey_lib::parse::ParseError> {
                        use ::mckey_lib::parse::layer2::Combinator as _;
                        #(#parse_stmts)*
                        ::std::result::Result::Ok(#ctor)
                    })() {
                        ::std::result::Result::Ok(__v) => return ::std::result::Result::Ok(__v),
                        ::std::result::Result::Err(__e) => {
                            #record
                        }
                    }
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(items: &[Item]) -> Vec<String> {
        items
            .iter()
            .filter_map(|it| match it {
                Item::Field { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn template_fields_and_soft_ws() {
        let items = parse_template("Card ~{id}: {win:hws} | {you:hws}").unwrap();
        assert!(matches!(items[0], Item::Lit(ref s) if s == "Card "));
        assert!(matches!(items[1], Item::SoftWs));
        assert!(matches!(&items[2], Item::Field { name, spec, .. }
            if name == "id" && spec.is_none()));
        assert!(matches!(&items[4], Item::Field { name, spec, .. }
            if name == "win" && spec.as_deref() == Some("hws")));
    }

    #[test]
    fn template_braces() {
        let items = parse_template("{{{inner}}}").unwrap();
        assert!(matches!(items[0], Item::Lit(ref s) if s == "{"));
        assert!(matches!(&items[1], Item::Field { name, .. } if name == "inner"));
        assert!(matches!(items[2], Item::Lit(ref s) if s == "}"));
    }

    #[test]
    fn hash_mode_is_error() {
        assert!(parse_template("{path#dirs}").is_err());
    }

    #[test]
    fn empty_sep_is_error() {
        assert!(parse_template("{win:}").is_err());
    }

    #[test]
    fn forbidden_spec_names() {
        assert!(parse_template("{xs:nl}").is_err());
        assert!(parse_template("{xs:ws}").is_err());
    }

    #[test]
    fn quoted_sep() {
        let items = parse_template("{vals:', '}").unwrap();
        assert!(matches!(&items[0], Item::Field { name, spec, .. }
            if name == "vals" && spec.as_deref() == Some("', '")));
    }

    #[test]
    fn strip_margin_is_opt_in() {
        let items = parse_template("\n  |A: {a}\n  |B: {b}\n").unwrap();
        assert!(matches!(items[0], Item::Lit(ref s) if s.starts_with("  |A: ")));

        let items = parse_template_margin("\n  |A: {a}\n  |B: {b}\n", true).unwrap();
        assert_eq!(names(&items), vec!["a", "b"]);
        assert!(matches!(items[0], Item::Lit(ref s) if s == "A: "));
    }

    #[test]
    fn quoted_brace_spec() {
        let items = parse_template("{items:'}'}").unwrap();
        assert!(matches!(&items[0], Item::Field { name, spec, .. }
            if name == "items" && spec.as_deref() == Some("'}'")));
    }

    #[test]
    fn empty_quoted_is_error() {
        assert!(parse_template("{xs:''}").is_err());
    }

    #[test]
    fn comma_named_spec() {
        let items = parse_template("{vals:comma}").unwrap();
        assert!(matches!(&items[0], Item::Field { name, spec, .. }
            if name == "vals" && spec.as_deref() == Some("comma")));
    }

    #[test]
    fn optional_field_is_error() {
        assert!(parse_template("{n}~{unit?}").is_err());
    }

    #[test]
    fn discard_is_error() {
        assert!(parse_template("X{_}{x}").is_err());
    }

    #[test]
    fn literal_tilde() {
        let items = parse_template("x~~{n}").unwrap();
        assert!(matches!(items[0], Item::Lit(ref s) if s == "x~"));
        assert!(matches!(&items[1], Item::Field { name, .. } if name == "n"));
    }
}
