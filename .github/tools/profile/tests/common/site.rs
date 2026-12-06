use super::Temp;

pub type SiteEdit = fn(&Temp);
pub type TextEdit = fn(&str) -> String;

pub const README: &str = r#"<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg 1x, .github/assets/banner.svg 2x">
    <img src=".github/assets/banner.svg" alt="Banner">
  </picture>
</p>

[Tools](#tools) · [Notes](docs/notes.md#notes)

## Tools

<p>
<a href="https://github.com/yungSNAT/Antifragile"><img src=".github/assets/cards/antifragile.svg" alt="Antifragile"></a>
</p>

- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.

## Forks

- [OldFork](https://github.com/yungSNAT/OldFork): kept for history (archived).

## Latest releases

<!-- releases:start -->
- 14 Nov 2026: [Antifragile v1.0.0](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0)
<!-- releases:end -->
"#;

pub const LLMS: &str = "# yungSNAT\n\n## Tools\n\n- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.\n";

pub fn site() -> Temp {
    let t = Temp::new();
    for svg in [
        ".github/assets/banner.svg",
        ".github/assets/banner-light.svg",
        ".github/assets/cards/antifragile.svg",
    ] {
        t.write(svg, "<svg/>\n");
    }
    t.write("docs/notes.md", "# Notes\n");
    t.write("README.md", README);
    t.write("llms.txt", LLMS);
    t
}

/// Runs the check on the site and returns what it printed.
pub fn expect(t: &Temp, code: u8, name: &str) -> String {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let got = profile::check::run(&t.0, &mut out, &mut err);
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    assert_eq!(got, code, "{name}: {printed}");
    printed
}

/// A fresh site with `text` appended to the README.
pub fn with_readme(text: &str) -> Temp {
    let t = site();
    t.append("README.md", text);
    t
}

pub fn edit_readme(t: &Temp, from: &str, to: &str) {
    let r = t.read("README.md");
    assert!(r.contains(from), "{from}");
    t.write("README.md", r.replace(from, to));
}
