use super::*;

#[test]
fn meshes_are_consistent() {
    for m in [
        sphere(40, 28),
        capsule(22, 8, 6),
        slab(4),
        drum(36),
        arch(28, 12),
        shell(),
        ground(),
    ] {
        assert_eq!(m.indices.len() % 3, 0);
        let n = m.vertices.len() as u32;
        assert!(m.indices.iter().all(|&i| i < n));
    }
}

#[test]
fn shell_normals_point_out() {
    let m = shell();
    let top = m.vertices.last().unwrap();
    assert!(top.nrm[1] > 0.9);
}
