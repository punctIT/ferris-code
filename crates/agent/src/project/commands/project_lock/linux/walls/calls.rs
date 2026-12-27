use std::io;

use libc::{
    AF_UNIX, AF_VSOCK, BPF_ABS, BPF_JEQ, BPF_JGE, BPF_JMP, BPF_JSET, BPF_K, BPF_LD, BPF_RET, BPF_W,
    CLONE_NEWUSER, ENOSYS, EPERM, PR_SET_SECCOMP, SECCOMP_MODE_FILTER, SECCOMP_RET_ALLOW,
    SECCOMP_RET_ERRNO, TIOCLINUX, TIOCSTI, c_long, sock_filter, sock_fprog,
};

const NUMBER: u32 = 0;
const COMPUTER: u32 = 4;
const FIRST_GIVEN: u32 = 16;
const SECOND_GIVEN: u32 = 24;

#[cfg(target_arch = "x86_64")]
const THIS_COMPUTER: u32 = 0xC000_003E;
#[cfg(target_arch = "aarch64")]
const THIS_COMPUTER: u32 = 0xC000_00B7;
const OTHER_WAY_TO_CALL: u32 = 0x4000_0000;

const REFUSED: [c_long; 26] = [
    libc::SYS_add_key,
    libc::SYS_bpf,
    libc::SYS_delete_module,
    libc::SYS_finit_module,
    libc::SYS_fsconfig,
    libc::SYS_fsmount,
    libc::SYS_fsopen,
    libc::SYS_fspick,
    libc::SYS_init_module,
    libc::SYS_kexec_load,
    libc::SYS_keyctl,
    libc::SYS_mount,
    libc::SYS_mount_setattr,
    libc::SYS_move_mount,
    libc::SYS_open_by_handle_at,
    libc::SYS_open_tree,
    libc::SYS_perf_event_open,
    libc::SYS_pivot_root,
    libc::SYS_quotactl,
    libc::SYS_reboot,
    libc::SYS_request_key,
    libc::SYS_setns,
    libc::SYS_swapoff,
    libc::SYS_swapon,
    libc::SYS_umount2,
    libc::SYS_userfaultfd,
];
const NOT_KNOWN: [c_long; 4] = [
    libc::SYS_clone3,
    libc::SYS_io_uring_enter,
    libc::SYS_io_uring_register,
    libc::SYS_io_uring_setup,
];

#[derive(Clone, Copy)]
enum When {
    Is(u32),
    Has(u32),
}

struct Rules(Vec<sock_filter>);

impl Rules {
    fn add(&mut self, code: u32, value: u32, (when_so, when_not): (u8, u8)) {
        self.0.push(sock_filter {
            code: code as u16,
            jt: when_so,
            jf: when_not,
            k: value,
        });
    }

    fn look_at(&mut self, place: u32) {
        self.add(BPF_LD | BPF_W | BPF_ABS, place, (0, 0));
    }

    fn refuse(&mut self, why: i32) {
        let answer = SECCOMP_RET_ERRNO | why.cast_unsigned();
        self.add(BPF_RET | BPF_K, answer, (0, 0));
    }

    fn refuse_call(&mut self, call: c_long, why: i32) {
        self.add(BPF_JMP | BPF_JEQ | BPF_K, call as u32, (0, 1));
        self.refuse(why);
    }

    fn refuse_given(&mut self, call: c_long, place: u32, when: When) {
        self.add(BPF_JMP | BPF_JEQ | BPF_K, call as u32, (0, 4));
        self.look_at(place);
        let (how, value) = match when {
            When::Is(value) => (BPF_JEQ, value),
            When::Has(value) => (BPF_JSET, value),
        };
        self.add(BPF_JMP | how | BPF_K, value, (0, 1));
        self.refuse(EPERM);
        self.look_at(NUMBER);
    }
}

pub fn allowed(online: bool) -> Box<[sock_filter]> {
    let mut rules = Rules(Vec::new());
    rules.look_at(COMPUTER);
    rules.add(BPF_JMP | BPF_JEQ | BPF_K, THIS_COMPUTER, (1, 0));
    rules.refuse(EPERM);
    rules.look_at(NUMBER);
    if cfg!(target_arch = "x86_64") {
        rules.add(BPF_JMP | BPF_JGE | BPF_K, OTHER_WAY_TO_CALL, (0, 1));
        rules.refuse(EPERM);
    }
    for call in REFUSED {
        rules.refuse_call(call, EPERM);
    }
    for call in NOT_KNOWN {
        rules.refuse_call(call, ENOSYS);
    }
    let new_user = When::Has(CLONE_NEWUSER.cast_unsigned());
    rules.refuse_given(libc::SYS_clone, FIRST_GIVEN, new_user);
    rules.refuse_given(libc::SYS_unshare, FIRST_GIVEN, new_user);
    for wish in [TIOCSTI, TIOCLINUX] {
        rules.refuse_given(libc::SYS_ioctl, SECOND_GIVEN, When::Is(wish as u32));
    }
    let not_kept_apart = [AF_VSOCK].into_iter().chain(online.then_some(AF_UNIX));
    for kind in not_kept_apart {
        let kind = When::Is(kind.cast_unsigned());
        rules.refuse_given(libc::SYS_socket, FIRST_GIVEN, kind);
    }
    rules.add(BPF_RET | BPF_K, SECCOMP_RET_ALLOW, (0, 0));
    rules.0.into()
}

pub fn allow_only(rules: &[sock_filter]) -> io::Result<()> {
    let program = sock_fprog {
        len: rules.len() as u16,
        filter: rules.as_ptr().cast_mut(),
    };
    let (mode, program) = (SECCOMP_MODE_FILTER, &raw const program);
    let done = unsafe { libc::prctl(PR_SET_SECCOMP, mode, program, 0, 0) };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
