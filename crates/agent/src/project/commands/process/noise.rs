use crate::project::commands::process::system;

const PROGRESS: [&str; 28] = [
    "attempting ",
    "building ",
    "checking ",
    "collecting ",
    "compiling ",
    "compressing ",
    "copying ",
    "counting ",
    "downloaded ",
    "downloading ",
    "enumerating ",
    "extracting ",
    "fetching ",
    "get:",
    "hit:",
    "ign:",
    "installing ",
    "obtaining ",
    "preparing ",
    "pulling ",
    "receiving ",
    "requirement already ",
    "resolving ",
    "selecting ",
    "setting up ",
    "uninstalling ",
    "unpacking ",
    "using cached ",
];
const TROUBLE: [&str; 14] = [
    "warn",
    "error",
    "fail",
    "denied",
    "not found",
    "conflict",
    "missing",
    "unable",
    "can't",
    "cannot",
    "could not",
    "couldn't",
    "invalid",
    "deprecat",
];
const BARS: [char; 8] = ['━', '█', '▏', '░', '▒', '─', '#', '='];
const LONG_BAR: usize = 10;
const WORTH_IT: usize = 6;
const REPEATED: usize = 3;

pub fn without_noise(lines: Vec<String>) -> Vec<String> {
    let says_nothing = |lines: &[String]| lines.iter().all(|line| line.trim().is_empty());
    let told = system::without_shell_noise(lines.clone());
    let told = if says_nothing(&told) { lines } else { told };
    without_repeats(without_progress(told))
}

fn without_progress(lines: Vec<String>) -> Vec<String> {
    let found = lines.iter().filter(|line| is_progress(line)).count();
    if found < WORTH_IT {
        return lines;
    }
    let mut kept = Vec::with_capacity(lines.len() - found + 1);
    let mut is_told = false;
    for line in lines {
        if !is_progress(&line) {
            kept.push(line);
        } else if !is_told {
            kept.push(format!("[{found} lines about progress were left out]"));
            is_told = true;
        }
    }
    kept
}

fn is_progress(line: &str) -> bool {
    let line = line.trim_start().to_lowercase();
    if TROUBLE.iter().any(|word| line.contains(word)) {
        return false;
    }
    let starts = |line: &str| PROGRESS.iter().any(|words| line.starts_with(words));
    let named = line
        .split_once(": ")
        .filter(|(name, _)| !name.contains(' '));
    starts(&line) || named.is_some_and(|(_, rest)| starts(rest)) || is_a_bar(&line)
}

fn is_a_bar(line: &str) -> bool {
    let bar = line.chars().filter(|c| BARS.contains(c)).count();
    bar >= LONG_BAR && (line.contains('%') || line.contains("/s") || line.contains("eta"))
}

fn without_repeats(lines: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::with_capacity(lines.len());
    for same in lines.chunk_by(|a, b| a == b) {
        let more = same.len() - 1;
        if same[0].is_empty() || more == 0 {
            kept.push(same[0].clone());
        } else if same.len() < REPEATED {
            kept.extend_from_slice(same);
        } else {
            kept.push(same[0].clone());
            kept.push(format!("[The same line {more} more times]"));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> String {
        without_noise(text.lines().map(str::to_owned).collect()).join("\n")
    }

    #[test]
    fn progress_is_counted_and_trouble_stays() {
        let text = "\
Collecting numpy
  Downloading numpy-2.4.0.whl (12 MB)
     ━━━━━━━━━━━━━━━━━━━ 12.1/12.1 MB 9.8 MB/s eta 0:00:00
Requirement already satisfied: six in ./lib
  Building wheel for old: finished with status 'error'
Installing collected packages: numpy, six
remote: Counting objects: 100% (9/9), done.
Get:1 http://archive.example.com stable InRelease
WARNING: old is deprecated
Successfully installed numpy-2.4.0";
        let expected = "\
[7 lines about progress were left out]
  Building wheel for old: finished with status 'error'
WARNING: old is deprecated
Successfully installed numpy-2.4.0";
        assert_eq!(told(text), expected);
    }

    #[test]
    fn a_few_lines_and_plain_lists_stay_as_they_are() {
        for text in [
            "Checking a\nCompiling b\nFinished",
            "GET / 200\nGET /a 200\nGET /b 200\nGET /c 404\nGET /d 200\nGET /e 200\nGET /f 200",
            "src/a.txt\nsrc/b.txt\nsrc/c.txt\nsrc/d.txt\nsrc/e.txt\nsrc/f.txt\nsrc/g.txt",
            "test one ... ok\ntest two ... ok\ntest three ... FAILED",
            "====== 3 passed ======",
        ] {
            assert_eq!(told(text), text);
        }
    }

    #[test]
    fn the_same_line_is_told_once() {
        let text = format!("start\n{}\n\n\nend", ["tick"; 40].join("\n"));
        let expected = "start\ntick\n[The same line 39 more times]\n\nend";
        assert_eq!(told(&text), expected);
        assert_eq!(told("a\na\nb"), "a\na\nb");
    }
}
