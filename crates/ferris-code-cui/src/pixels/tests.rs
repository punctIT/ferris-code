use appcui::graphics::{Color, Surface};

use super::*;

const RED: Color = Color::RGB(200, 0, 0);
const BLUE: Color = Color::RGB(0, 0, 200);

#[test]
fn two_dots_share_a_cell() {
    let mut canvas = Canvas::new(4, 1);
    canvas.dot(0.0, 0.0, RED);
    canvas.dot(1.0, 1.0, RED);
    canvas.line((2.0, 0.0), (2.0, 1.0), RED);
    canvas.dot(3.0, 0.0, RED);
    canvas.dot(3.0, 1.0, BLUE);
    canvas.dot(-1.0, 0.0, BLUE);
    canvas.dot(4.0, 7.0, BLUE);
    let mut surface = Surface::new(4, 1);
    canvas.paint(&mut surface, 0, 0);
    let cell = |x| *surface.char(x, 0).unwrap();
    assert_eq!((cell(0).code, cell(0).foreground), ('▀', RED));
    assert_eq!((cell(1).code, cell(1).foreground), ('▄', RED));
    assert_eq!((cell(2).code, cell(2).background), (' ', RED));
    let both = (cell(3).code, cell(3).background, cell(3).foreground);
    assert_eq!(both, ('▄', RED, BLUE));
}

#[test]
fn shades_stay_between_their_ends() {
    assert_eq!(mix([0.0; 3], [10.0; 3], 0.5), [5.0; 3]);
    assert_eq!(mix([0.0; 3], [10.0; 3], 7.0), [10.0; 3]);
    assert_eq!((rise(0.0, 2.0, -1.0), rise(0.0, 2.0, 3.0)), (0.0, 1.0));
    assert_eq!((rise(4.0, 0.0, 5.0), rise(4.0, 0.0, 0.0)), (0.0, 1.0));
    for i in 0..200 {
        let place = f64::from(i) * 0.37;
        assert!((0.0..=1.0).contains(&noise(place, -place)));
    }
}
