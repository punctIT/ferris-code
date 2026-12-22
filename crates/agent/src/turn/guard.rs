use crate::provider::Call;
use crate::tools::may_repeat;
use crate::turn::Halt;

const SAME_IN_A_ROW: usize = 3;
const WRONG_IN_A_ROW: usize = 4;

#[derive(Default)]
pub struct Guard {
    last: Vec<(String, String)>,
    same: usize,
    wrong: usize,
}

impl Guard {
    pub fn check(&mut self, calls: &[Call], understood: bool) -> Option<Halt> {
        let made: Vec<(String, String)> = calls
            .iter()
            .map(|call| (call.name.clone(), call.arguments.clone()))
            .collect();
        let waiting = calls.iter().all(may_repeat);
        let same = made == self.last && !waiting;
        self.same = if same { self.same + 1 } else { 1 };
        self.wrong = if understood { 0 } else { self.wrong + 1 };
        self.last = made;
        if self.wrong >= WRONG_IN_A_ROW {
            Some(Halt::Confused)
        } else if self.same >= SAME_IN_A_ROW {
            Some(Halt::Repeating)
        } else {
            None
        }
    }
}
