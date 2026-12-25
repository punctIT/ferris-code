use crate::platform::pdf::{Paper, Trouble};

fn pdf(pages: usize) -> Vec<u8> {
    let mut text = b"%PDF-1.4\n".to_vec();
    let mut places = Vec::new();
    let kids: Vec<String> = (0..pages).map(|i| format!("{} 0 R", 4 + i)).collect();
    let mark = "0 0 1 rg 0 0 100 100 re f";
    let mut objects = vec![
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        format!("<</Type/Pages/Count {pages}/Kids[{}]>>", kids.join(" ")),
        format!("<</Length {}>>stream\n{mark}\nendstream", mark.len()),
    ];
    objects
        .extend((0..pages).map(|_| {
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 400]/Contents 3 0 R>>".to_owned()
        }));
    for (i, object) in objects.iter().enumerate() {
        places.push(text.len());
        text.extend(format!("{} 0 obj\n{object}\nendobj\n", i + 1).bytes());
    }
    let start = text.len();
    let count = objects.len() + 1;
    text.extend(format!("xref\n0 {count}\n0000000000 65535 f \n").bytes());
    for place in places {
        text.extend(format!("{place:010} 00000 n \n").bytes());
    }
    let end = format!("trailer<</Size {count}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF");
    text.extend(end.bytes());
    text
}

#[test]
fn pages_are_drawn_as_wide_as_asked() {
    let paper = Paper::open(&pdf(2)).unwrap();
    let sizes = paper.sizes();
    assert_eq!(sizes.len(), 2);
    assert!((sizes[0].y / sizes[0].x - 2.0).abs() < 0.01);
    let drawn = paper.draw(1, 300).unwrap();
    assert_eq!(drawn.resolution(), [300, 600]);
    let at = |x: usize, y: usize| drawn.pixels()[y * 300 + x].to_array();
    assert_eq!(at(20, 580), [0, 0, 255, 255]);
    assert_eq!(at(280, 20), [255, 255, 255, 255]);
    assert!(paper.draw(7, 300).is_none());
}

#[test]
fn other_files_are_not_pdfs() {
    assert_eq!(Paper::open(b"just words").err(), Some(Trouble::CantRead));
    assert_eq!(Paper::open(b"").err(), Some(Trouble::CantRead));
}
