use super::*;
use serde_json::json;

/// A synthetic letterhead as Master Data publishes a company profile revision.
fn letterhead() -> Letterhead {
    serde_json::from_value(json!({
        "id": "6a3c1f0e-0000-4000-8000-000000000001", "revision": 3,
        "legal_name": "Beispiel Maschinenbau GmbH",
        "address": {"street": "Musterstraße 12", "postal_code": "70565",
                    "city": "Stuttgart", "country": "DE"},
        "contact_lines": ["Phone +49 711 000000-0", "info@machine-builder.example.com"],
        "vat_id": "DE000000001", "tax_number": "99/000/00001", "register_entry": "Amtsgericht Stuttgart HRB 000001",
        "bank": {"bank_name": "Beispielbank Stuttgart", "iban": "DE22600501010001234567",
                 "bic": "SOLADEST600"},
        "footer_text": "Managing directors: Erika Beispiel, Max Muster",
        "accent_color": "#1F4E79",
        "logo": null, "updated_at": "2026-12-14T09:00:00Z",
    }))
    .unwrap()
}

/// A 4 x 2 RGBA PNG with a transparent pixel.
fn logo() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 4, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let mut pixels = [31_u8, 78, 121, 255].repeat(8);
    pixels[3] = 0;
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    bytes
}

fn letter() -> Letter {
    Letter {
        title: "Purchase order".into(),
        number: "PO-00000007".into(),
        facts: vec![("Date".into(), "2026-12-15".into())],
        notice: None,
        recipient: Recipient {
            label: "Supplier".into(),
            name: "Synthetische Teile GmbH".into(),
            lines: vec![
                "Hauptstraße 1".into(),
                "12345 Teilstadt".into(),
                "DE".into(),
            ],
        },
        language: Language::English,
    }
}

fn write(letterhead: Option<&Letterhead>, rows: usize) -> Vec<u8> {
    let mut document = Document::new(letter(), letterhead);
    for row in 0..rows {
        if document.reserve(26.0) {
            document.left(BOLD, 9.0, LEFT, document.y, "Article");
        }
        let y = document.y;
        document.left(REGULAR, 9.0, LEFT, y, &format!("Line {row}"));
        document.y = y - 26.0;
    }
    document.finish()
}

#[test]
fn writes_the_letter_head_and_the_same_bytes_again() {
    let bytes = write(None, 2);
    assert!(bytes.starts_with(b"%PDF-1.4"));
    let text = String::from_utf8_lossy(&bytes);
    for expected in [
        "(Purchase order PO-00000007)",
        "(Supplier)",
        "(Line 1)",
        "Page 1 of 1)",
    ] {
        assert!(text.contains(expected), "{expected}");
    }
    assert!(!text.contains("/Logo") && !text.contains("IBAN"));
    assert_eq!(write(None, 2), bytes);
}

#[test]
fn prints_the_letterhead_logo_and_footer_on_every_page() {
    let mut head = letterhead();
    head.logo = Some(logo());
    assert_eq!(
        head.accent(),
        Some((31.0 / 255.0, 78.0 / 255.0, 121.0 / 255.0))
    );
    let picture = head.picture().expect("logo");
    assert_eq!((picture.width, picture.height), (4, 2));
    assert!(picture.alpha.is_some());
    let bytes = write(Some(&head), 60);
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Logo") && text.contains("/SMask"));
    let pages = text.matches("(IBAN DE22 6005 0101 0001 2345 67)").count();
    assert!(pages >= 3, "footer on each page");
    assert_eq!(text.matches("Page ").count(), pages);
    assert!(text.contains("/Author (Beispiel Maschinenbau GmbH)"));
}

#[test]
fn a_german_letter_prints_its_footer_in_german() {
    let mut german = letter();
    german.language = Language::German;
    let head = letterhead();
    let bytes = Document::new(german, Some(&head)).finish();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Seite 1 von 1)") && text.contains("(USt-IdNr. DE000000001)"));
    assert!(text.contains("(Steuernr. 99/000/00001)"));
    assert!(!text.contains("Page ") && !text.contains("VAT ID"));
    assert_eq!(Language::of("DE"), Language::German);
    assert_eq!(Language::German.amount("1234.5"), "1.234,50");
    assert_eq!(
        Language::German.date("2027-01-13T23:00:00Z", true),
        "13.01.2027 23:00 UTC"
    );
    assert_eq!(Language::German.date("soon", false), "soon");
    assert_eq!(Language::English.date("2027-01-13", false), "2027-01-13");
}

#[test]
fn formats_text_for_print() {
    assert_eq!(amount("0.5"), "0.50");
    assert_eq!(amount("1234567.125"), "1,234,567.125");
    assert_eq!(amount("-1000.00"), "-1,000.00");
    assert_eq!(date("2027-01-13T23:00:00.5Z", true), "2027-01-13 23:00 UTC");
    assert_eq!(date("2027-01-13T23:00:00Z", false), "2027-01-13");
    assert_eq!(win_ansi("€ä\u{1F600}\n"), b"\x80\xe4? ");
    assert_eq!(win_ansi("„Škoda“ ž™"), b"\x84\x8akoda\x93 \x9e\x99");
    assert_eq!(win_ansi("Łódź Győr a\u{308}"), b"L\xf3dz Gyor \xe4");
    let cut = fit(&"W".repeat(80), REGULAR, 9.0, 100.0);
    assert!(cut.ends_with(b"...") && width(&cut, REGULAR, 9.0) <= 100.0);
}

#[test]
fn a_formatted_text_keeps_every_word_its_style_and_the_column() {
    let text: FormattedText = "Lieferung und **Montage der Anlage, betriebsbereit**, mit \
        *Einweisung*.\nZweite Zeile\n\n- Roboter mit Greifer und Podest für die Beladung\n- Regal\n\n\
        9. Test\n10. Donaudampfschifffahrtsgesellschaftskapitänspatent"
        .parse()
        .unwrap();
    let max = 110.0;
    let lines = text_lines(&text, 9.0, max);
    let mut printed = String::new();
    for line in &lines {
        assert!(line.indent * 9.0 + runs_width(&line.runs, 9.0) <= max);
        for (_, bytes) in &line.runs {
            printed.extend(bytes.iter().map(|&b| char::from(b)));
        }
        printed.push('|');
    }
    // Only spaces at the breaks and the marks are gone.
    assert_eq!(
        printed.replace(['|', ' '], ""),
        text.plain().replace([' ', '\n'], "")
    );
    let markers: Vec<_> = lines
        .iter()
        .filter_map(|line| line.marker.clone())
        .collect();
    assert_eq!(
        markers,
        [
            win_ansi("•"),
            win_ansi("•"),
            b"9.".to_vec(),
            b"10.".to_vec()
        ]
    );
    assert_eq!(lines.iter().filter(|line| line.starts_block).count(), 2);
    let fonts: Vec<_> = lines
        .iter()
        .flat_map(|line| line.runs.iter().map(|run| run.0))
        .collect();
    assert!(fonts.contains(&BOLD) && fonts.contains(&ITALIC));

    let mut document = Document::new(letter(), None);
    for line in &lines {
        document.text_line(9.0, LEFT, document.y, line);
        document.y -= 11.0;
    }
    let pdf = document.finish();
    assert!(String::from_utf8_lossy(&pdf).contains("/BaseFont /Helvetica-Oblique"));
}
