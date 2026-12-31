use appcui::prelude::*;

use crate::dialogs::typing::Field;

#[ModalWindow(events = ButtonEvents + WindowEvents, response = String)]
struct Naming {
    name: Handle<Field>,
    save: Handle<Button>,
}

pub fn name(title: &str) -> Option<String> {
    Naming::new(title).show()
}

impl Naming {
    fn new(title: &str) -> Self {
        let mut naming = Self {
            base: ModalWindow::with_type(
                "Rename this session",
                layout!("a:c,w:62,h:7"),
                window::Flags::None,
                window::Type::Rounded,
                window::Background::Normal,
            ),
            name: Handle::None,
            save: Handle::None,
        };
        naming.save = naming.add(button!("&Save,r:14,b:0,w:11,type:flat"));
        naming.add(button!("&Cancel,r:1,b:0,w:12,type:flat"));
        naming.name = naming.add(Field::new(title, layout!("l:1,t:1,r:1,h:1")));
        naming
    }

    fn save(&mut self) {
        let name = self.control(self.name).map(Field::written);
        if let Some(name) = name.filter(|name| !name.is_empty()) {
            self.exit_with(name);
        }
    }
}

impl ButtonEvents for Naming {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.save {
            self.save();
        } else {
            self.exit();
        }
        EventProcessStatus::Processed
    }
}

impl WindowEvents for Naming {
    fn on_accept(&mut self) {
        self.save();
    }
}
