//! The check's scanners: heading slugs, bullets, link targets and anchors.

mod common;

use common::site::*;

#[test]
fn unicode_heading_slugs() {
    let cases = [
        (
            0,
            "GitHub heading slugs for Unicode dashes, symbols, emoji, tags and letters pass",
            "\n## Tools — notes\n## Tools—tight\n## Tools – en-dash\n## 🚀 Quick start\n## Quick 🚀 start\n## Quick start 🚀\n## Check ✅ done\n## Warn ⚠️ note\n## Family 👨‍👩‍👧 test\n## École Café\n## Quotes “smart” ‘single’\n## Hello — World\n## Hello – World\n## Math ⟂ perp ⟶ arrow ⠁ braille\n## Sup ⁰ ⁱ ⁴ ⁺ ⁿ ₀ ₊ ₐ\n## England 🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f} flag\n## Care ℅ ℞ ℮\n## Tilde ⸯ vert\n## Seg 🯰🯹 digits\n\n[Em](#tools--notes) [Tight](#toolstight) [En](#tools--en-dash) [Lead](#-quick-start) [Mid](#quick--start) [Trail](#quick-start-) [Check](#check--done) [Warn](#warn-\u{fe0f}-note) [WarnPct](#warn-%ef%b8%8f-note) [Family](#family-\u{200d}\u{200d}-test) [Cafe](#école-café) [CafeUp](#École-Café) [CafePct](#%c3%a9cole-caf%c3%a9) [Quotes](#quotes-smart-single) [H1](#hello--world) [H2](#hello--world-1) [Math](#math--perp--arrow--braille) [Sup](#sup--ⁱ---ⁿ---ₐ) [England](#england--flag) [Care](#care---) [Tilde](#tilde-ⸯ-vert) [Seg](#seg-🯰🯹-digits)\n",
        ),
        (
            1,
            "fragment retaining em dash fails",
            "\n## Tools — notes\n\n[Bad](#tools-—-notes)\n",
        ),
        (
            1,
            "fragment dropping leading hyphen after leading emoji fails",
            "\n## 🚀 Quick start\n\n[Bad](#quick-start)\n",
        ),
        (
            1,
            "emoji-only heading produces no anchor",
            "\n## 🚀\n\n[Bad](#🚀)\n",
        ),
        (
            1,
            "fragment dropping U+FE0F variation selector fails",
            "\n## Warn ⚠️ note\n\n[Bad](#warn--note)\n",
        ),
        (
            1,
            "percent-encoded NUL in fragment fails",
            "\n[Bad](#tools%00)\n",
        ),
        (
            0,
            "GitHub Unicode lowercase heading slugs (Greek, Cyrillic, Latin-Extended, Armenian, fullwidth, Deseret) pass",
            "\n## ΔΟΚΙΜΗ\n## ΟΔΟΣ ΣΙΓΜΑ\n## ΆΈΉΊΌΎΏ\n## ПРИВЕТ ЁЖ\n## ČŘŠŽ ŁİŸ ẞ\n## ԱԲԳ\n## ＡＢＺ\n## 𐐀𐐁\n\n[Gr](#δοκιμη) [GrUp](#ΔΟΚΙΜΗ) [GrPct](#%ce%b4%ce%bf%ce%ba%ce%b9%ce%bc%ce%b7) [Sig](#οδοσ-σιγμα) [GrAcc](#άέήίόύώ) [Cyr](#привет-ёж) [Lat](#čřšž-łi\u{307}ÿ-ß) [Arm](#աբգ) [Fw](#ａｂｚ) [Des](#𐐨𐐩)\n",
        ),
        (
            1,
            "lowercase Greek fragment differing in case from HTML id fails",
            "\n<a id=\"ΔΟΚΙΜΗ\"></a>\n\n[Bad](#δοκιμη)\n",
        ),
        (
            0,
            "a percent sign that is not an escape stays literal",
            "\n## 100% sure\n\n[Sure](#100-sure) [Pct](#100%zz)\n<a id=\"100%zz\"></a>\n",
        ),
        (
            0,
            "HTML tags and empty link text in a heading",
            "\n## <b>Bold</b> <> [](docs/notes.md) and [a]\n\n[Bold](#bold---and-a)\n",
        ),
    ];
    for (code, name, text) in cases {
        expect(&with_readme(text), code, name);
    }
}

fn bullets(text: &str) -> Vec<String> {
    let (active, archived) = profile::bullet_repos(text.as_bytes());
    active
        .into_iter()
        .map(|r| format!("active\t{r}"))
        .chain(archived.into_iter().map(|r| format!("archived\t{r}")))
        .collect()
}

#[test]
fn bullet_repositories_and_fences() {
    assert_eq!(
        bullets("```\n- [Inside](https://github.com/yungSNAT/Inside)\n"),
        Vec::<String>::new(),
        "an unclosed fence hides the rest of a file"
    );
    assert_eq!(
        bullets("- [AfterFence](https://github.com/yungSNAT/AfterFence)\n"),
        ["active\tAfterFence"],
        "each file starts outside a fence"
    );
    let nested = "````markdown\n```\n- [FakeInner](https://github.com/yungSNAT/FakeInner)\n```\n- [StillFenced](https://github.com/yungSNAT/StillFenced)\n~~~~\n- [AlsoFenced](https://github.com/yungSNAT/AlsoFenced)\n````\n~~~\n```\n- [InsideTilde](https://github.com/yungSNAT/InsideTilde)\n~~~\n- [AfterNested](https://github.com/yungSNAT/AfterNested)\n";
    assert_eq!(
        bullets(nested),
        ["active\tAfterNested"],
        "a fence closed on a shorter or mismatched delimiter"
    );
    let openers = "    ```\n- [AfterFourSpaceOpener](https://github.com/yungSNAT/AfterFourSpaceOpener)\n```info`with-backtick\n- [AfterBacktickInfo](https://github.com/yungSNAT/AfterBacktickInfo)\n";
    assert_eq!(
        bullets(openers),
        ["active\tAfterFourSpaceOpener", "active\tAfterBacktickInfo"],
        "an invalid delimiter opened a fence"
    );
    let indent = "   ```\n    ```\n- [StillInsideFourSpace](https://github.com/yungSNAT/StillInsideFourSpace)\n   ```\n- [AfterThreeSpaceClose](https://github.com/yungSNAT/AfterThreeSpaceClose)\n";
    assert_eq!(
        bullets(indent),
        ["active\tAfterThreeSpaceClose"],
        "a 4-space-indented delimiter closed a fence"
    );
    let tabs = "\t```\n- [AfterTabOpener](https://github.com/yungSNAT/AfterTabOpener)\n~~~\n\t~~~\n- [StillInsideTab](https://github.com/yungSNAT/StillInsideTab)\n~~~\n- [AfterTabClose](https://github.com/yungSNAT/AfterTabClose)\n";
    assert_eq!(
        bullets(tabs),
        ["active\tAfterTabOpener", "active\tAfterTabClose"],
        "a tab-indented delimiter was a fence"
    );
    let shapes = "- [A](https://github.com/yungSNAT/B)\n- [](https://github.com/yungSNAT/)\n- [C](https://github.com/yungSNAT/C\n- [D](https://github.com/yungSNAT/D.git) (ARCHIVED)\n- [D](https://github.com/yungSNAT/D)\n- [E](https://github.com/yungSNAT/E) (archived)\n- [E](https://github.com/yungSNAT/E) (archived)\n";
    assert_eq!(
        bullets(shapes),
        ["active\tD", "archived\tE"],
        "bullet shapes"
    );
    assert_eq!(
        bullets("- [X](https://github.com/yungSNAT/X)"),
        ["active\tX"],
        "a last line without a newline"
    );
}

#[test]
fn link_target_scanner() {
    let text = "<img srcset=\"\">\n<img srcset=\"data:image/png;base64,\">\n<img srcset=\"data:image/png;base64,AAAA 2x\">\n<img srcset=\"data:image/png;base64,AAAA 2x, \">\n<img srcset=\"banner.svg 1x, \">\n<a href=\"incomplete\n[blank]:\n[angle](<docs/notes.md>)\n[unclosed](<unfinished\n[nested](images/icon(foo).svg)\n[ref]: <unclosed\n`unpaired [x](y.md)\n<img srcset=\" a.svg 1x , data:x,y , b.svg\">\n";
    let got: Vec<String> = profile::check::link_targets(text.as_bytes())
        .into_iter()
        .map(|(k, n, t)| format!("{k}\t{n}\t{}", String::from_utf8_lossy(&t)))
        .collect();
    let want = [
        "image\t1\t",
        "image\t2\tdata:image/png;base64",
        "image\t2\t",
        "image\t3\tdata:image/png;base64,AAAA",
        "image\t4\tdata:image/png;base64,AAAA",
        "image\t4\t",
        "image\t5\tbanner.svg",
        "image\t5\t",
        "link\t7\t",
        "link\t8\tdocs/notes.md",
        "link\t10\timages/icon(foo).svg",
        "link\t11\t",
        "link\t12\ty.md",
        "image\t13\ta.svg",
        "image\t13\tdata:x,y",
        "image\t13\tb.svg",
    ];
    assert_eq!(got, want);
}

#[test]
fn anchors_in_fences_and_names() {
    let file = "```\n## Fenced\n```\n<a name=\"named\"></a> <b name=\"not-anchor\"></b>\n`<a id=\"code\">`\n# Plain\n####### Seven\n#NoSpace\n";
    let has = |w: &str| profile::check::has_anchor(file.as_bytes(), w.as_bytes());
    assert!(has("named") && has("plain"));
    assert!(!has("fenced") && !has("code") && !has("seven") && !has("nospace"));
}
