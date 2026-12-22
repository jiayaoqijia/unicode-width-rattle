
// Added by unicode-width-rattle's tools/dump.sh to a copy of the crate, and not part of the crate.
/// What the private lookups give for every character, one line each.
#[doc(hidden)]
pub fn dump_for_rattle() -> std::string::String {
    use std::fmt::Write;
    let mut out = std::string::String::new();
    for c in '\0'..=char::MAX {
        let (w, info) = lookup::lookup_width(c);
        let (wc, infoc) = lookup::lookup_width_cjk(c);
        let props = [
            props::is_joining_group_lam(c),
            props::is_ligature_transparent(c),
            props::starts_emoji_presentation_seq(c),
            props::starts_non_ideographic_text_presentation_seq(c),
            props::is_emoji_modifier_base(c),
            props::is_transparent_zero_width(c),
            props::is_solidus_transparent(c),
        ];
        let bits: u32 = props.iter().enumerate().map(|(i, &b)| (b as u32) << i).sum();
        // The state is private, and its `Debug` prints `WidthInfo(n)`.
        let number = |info: width_info::WidthInfo| {
            let text = std::format!("{:?}", info);
            text.trim_start_matches("WidthInfo(").trim_end_matches(')').parse::<u16>().unwrap()
        };
        writeln!(out, "{:X} {} {} {} {} {}", c as u32, w, number(info), wc, number(infoc), bits).unwrap();
    }
    out
}
