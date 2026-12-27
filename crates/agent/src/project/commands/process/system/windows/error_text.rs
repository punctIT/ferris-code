const PLACE: &str = "At line:";
const CODE: &str = "+ ";
const DETAIL: &str = "+ CategoryInfo ";
const LAST_DETAIL: &str = "+ FullyQualifiedErrorId ";

#[derive(Clone, Copy, PartialEq)]
enum Inside {
    Nothing,
    Place,
    Details,
}

pub fn without_shell_noise(mut lines: Vec<String>) -> Vec<String> {
    let mut inside = Inside::Nothing;
    lines.retain(|whole| {
        let line = whole.trim();
        let wrapped = inside == Inside::Details && whole.starts_with(' ') && !line.is_empty();
        inside = if line.starts_with(PLACE) && line.contains(" char:") {
            Inside::Place
        } else if line.starts_with(LAST_DETAIL) {
            inside = Inside::Nothing;
            return false;
        } else if line.starts_with(DETAIL) || wrapped {
            Inside::Details
        } else if inside == Inside::Place && line.starts_with(CODE) {
            Inside::Place
        } else {
            Inside::Nothing
        };
        inside == Inside::Nothing
    });
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Vec<String> {
        without_shell_noise(text.lines().map(str::to_owned).collect())
    }

    #[test]
    fn an_error_is_told_without_where_the_shell_met_it() {
        let text = "\
npm : warn old
At line:3 char:1
+ npm install 2>&1
+ ~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (npm warn old:String) [], Re
   moteException
    + FullyQualifiedErrorId : NativeCommandError
added 3 packages
+ express@5.1.0";
        let expected = ["npm : warn old", "added 3 packages", "+ express@5.1.0"];
        assert_eq!(told(text), expected);
    }

    #[test]
    fn what_is_wrong_with_a_command_is_always_told() {
        let text = "\
At line:3 char:6
+ cd . && echo x && echo y
+      ~~
The token '&&' is not a valid statement separator in this version.
At line:3 char:16
+ cd . && echo x && echo y
+                ~~
Missing closing '}' in statement block.
    + CategoryInfo          : ParserError: (:) [], ParentContainsErrorRecordException
    + FullyQualifiedErrorId : InvalidEndOfLine";
        let expected = [
            "The token '&&' is not a valid statement separator in this version.",
            "Missing closing '}' in statement block.",
        ];
        assert_eq!(told(text), expected);
    }
}
