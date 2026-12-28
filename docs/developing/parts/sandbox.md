# The sandbox

`crates/sandbox` runs one command so that it reaches its project and little else. It knows nothing about agents, sessions or the app: `agent` gives it a prepared
`Command`, a folder and a `Reach`, and gets back the running command. This page is about how it is built. What a user sees of it is in
[Working with the agent](../../using/using-the-agent.md#the-sandbox).

## What the others use

| Name                             | What it is                                                                                      |
| -------------------------------- | ----------------------------------------------------------------------------------------------- |
| `Reach`                          | How far a command gets: `Project`, `Online` (the same with internet) or `Everything`, which is no sandbox at all |
| `start`                          | Starts a command inside and returns `Locked`, a `Family` and a `Room`                           |
| `Locked`                         | The command itself, to wait for its end                                                         |
| `Family`                         | Everything the command started. Dropping it ends them all. Commands without a sandbox and MCP servers use it too |
| `Room`                           | What lives as long as the command. `Room::wish` tells what it tries and can't do while it still runs, and `Room::let_online` gives it the internet without starting it again |
| `is_possible`, `is_ready`        | Whether this computer can do it, and whether a project was prepared before                      |
| `at_least`                       | What a command is known to need, by the name of its program, so the user is asked once, before it starts |
| `hides`                          | Whether a file the command couldn't find is there and only hidden                               |
| `SIGNS`, `SIGNS_OF_NO_INTERNET`, `LIMITS` | The words of a refusal, and what the model is told about it                            |

On Linux `Room` does nothing, because there a command without internet has an error in a moment, and its network can't be changed later.

## What is where

| Folder          | What it does                                                                                                   |
| --------------- | -------------------------------------------------------------------------------------------------------------- |
| `surroundings/` | What a command gets on both systems: a home of its own, the tools of the user to read (`tools.rs`), the folders of the project it can't change (`kept.rs`) and the variables without the secret ones (`secrets.rs`) |
| `needs/`        | Which programs need more, and how a line is split into the programs it starts. `System` has what differs between the systems |
| `family/`       | Ending a command with everything it started, one file for each system                                          |
| `windows/`      | The sandbox on Windows                                                                                         |
| `linux/`        | The sandbox on Linux                                                                                           |
| `missing.rs`    | Any other system: `is_possible` says no, the setting isn't shown, and the question says that a command can do anything |
| `tests/`        | The ways out, each of which has to fail                                                                        |

## What both systems keep to

- **Everything is closed until something opens it.** The command gets a list of places, and what isn't on it can't be reached. A forgotten place is then a command that asks, not a file that leaks.
- **What starts programs later is kept from changing**: `.git`, `.ferris`, `.claude`, `.idea` and `.vscode`, when they are there. If one of them is a link, nothing starts, because a command could have
  made it to be shown what is behind it.
- **A tool is where it says.** `is_where_it_says` leaves out a folder of `PATH` that is in the project, or that is a link into another folder of the user: a command could have put it there.
- **Variables with secrets are left out**, by their name and by what they hold: the beginning of a known key, or an address with a password. A proxy with a password is given only to a command with internet.
- **There is a limit to how many programs run at once**, so a command that starts itself again and again doesn't stop the computer.

## On Windows

Two things keep a command in, a token and a job. Neither needs an administrator, a driver or another account.

**The token** (`access/token.rs`) is a copy of the user's, without its privileges and with a second list of names. Windows then checks everything twice: once for the user and once for that list, and both have to be
allowed. On the list are:

- the mark of the project, a SID no account has, made from its path. `folder.rs` puts it on the project and on the temporary folder, with the right to change files. What is kept from changing gets an entry that says no, and `.git` is
  held open meanwhile, so it can't be renamed away;
- the mark of all commands, which may read the tools of the user (`readable.rs`);
- `Users`, `RESTRICTED` and `Everyone`, without which no program starts.

The user isn't on it, nor the SID of the sign-in. So whatever belongs only to the user is closed: files, the registry for writing, other processes, saved passwords, the pipe of the service, the scheduler, and the programs that would start something for it.
`RESTRICTED` can read most of the user's part of the registry, so `registry.rs` closes the places where programs such as WinSCP, PuTTY and VNC keep their passwords.

**The job** (`room/limits.rs`) already holds the command and everything it starts. It also forbids using windows and handles from outside, the clipboard and the settings of the system, and lets out one byte a second. That is too little
for a connection, so there is no internet, but it doesn't touch what stays on this computer, such as `localhost`. Taking this limit off is what a yes to the internet does, while the command runs.

What else is in `room/`:

- `desktop.rs` gives commands a window station and a desktop of their own, so they never see the user's, or its keys and its clipboard. A window that opens there would be seen by nobody, so `window_of` finds it and the user is asked.
- `internet.rs` finds connections that wait for an answer which can't come.
- `names.rs` lets the programs of a command share locks with each other by name, as `cargo` and `rustc` do. New names in the session of the user get an entry for the group of whoever made them, and commands have a group of
  their own there (`Users`). Where the group of the user holds other people too (`access/group.rs`), this would open the user's names to them, so it stays off, and `needs/` has `cargo` ask to run without the sandbox.

What stays open:

- *Files that every account may read* can be read, because `Users` and `Everyone` are on the list. The same goes for the few folders that every account may write to.
- *Variables the user saved for the account* are in `HKCU\Environment`, and a command can read them there, although they are left out of its own. Closing that key keeps PowerShell from starting.
- *Names of sites* are looked up by a service of Windows, for the command, and `ping` is sent by the system. So a few letters can get out inside the name that is asked for.
- *Names of locks and shared memory* can be made before another program makes them, though not opened when they exist.
- *Pipes* that Node and Python make for their children let in only the user, so these children can't talk to them (`spawn EPERM`, `WinError 5`). That is why `npm`, tools built on it and `uvicorn --reload` are on the list of those that never work inside, next to `docker`
  and the programs of Git Bash.

What we tried and left out:

- *A low integrity level* would also close the folders that every account may write to. It can only write to a project marked as low, and then every program built there starts as low for the user too, and fails in strange ways.
- *An AppContainer* closes more, but Node can't find its own files in it.
- *A Windows account of its own* would close all that stays open, but it needs an administrator to make it.

## On Linux

Before it becomes the command, the new process moves into namespaces of its own (`walls/`): for users, mounts, processes, messages and the name of the computer, and one for the network when it has no internet.

**Its root** is a new one, made from an empty folder in memory: `seen.rs` lists what is put there, and all of it can only be read, except the project and its own home and `/tmp`. The home of the user is there with only the tools in it. Of `/var` there is what programs
need, without logs and mail. `mounts.rs` never goes through a link to a place it shows, also when one appears after it was checked. What isn't on the list doesn't exist for the command, such
as the sockets with which it could ask a program outside to do the work: the service, `systemd`, the keyring, Docker, the session bus. A command that looks for a file of the user is told *No such file*, so `hidden.rs` compares what it named with what is really there: when only the sandbox hides it, the user is asked.

**The kernel** is asked for less. The process gives up all its rights over the namespace, and `calls.rs` sets a `seccomp` filter:

- calls that no build needs are refused, those that were a way out before among them;
- calls newer than `LAST_KNOWN` are answered as if the kernel didn't have them. Whoever raises that number reads first what the new ones do;
- sockets are only for the internet, for programs inside, and for the few questions to the kernel that tools ask.

**Processes** (`processes.rs`). The first one of the namespace is a small one that only
waits for the others; `hide_what_it_knows` keeps them from reading its memory, which began as a copy of the service, and `pass_on_nothing_open` closes the files the service had open. Nothing has to be cleaned up: everything is gone with the last process.

`localhost` works inside, but it is another one than the user's, so a server that somebody should open needs `Online`.

`is_possible` tries all this once with an empty command. Ubuntu allows such namespaces only to programs with an AppArmor profile, so the `.deb` brings one. As `root` there is no sandbox.

## What runs outside it

The service reads the project with the rights of the user, so it has to expect whatever a command left there:

- `project/git/program/` in `service` starts git. To only look, `Git::that_only_looks` switches off everything a repository can name to be started: the file monitor, hooks, filters, other programs for
  differences, and fetching. A commit, a push or a new branch that the user asks for runs hooks and filters, as git always does.
- Rules, skills, agents and boards are read only from inside the project, never through a link that leads out of it.
- `.ferris/allowed.toml` counts only for [what the user agreed to](service.md).

## The tests

Each test in `tests/` starts a real command that tries a way out, and passes when it fails. If you find a new one, write that test first, see it get through, then close it. A change here needs both systems:

```sh
cargo test -p sandbox
```

On a Linux without such namespaces these tests say so and try nothing, so look for that line.

---

[All pages](../../README.md)
