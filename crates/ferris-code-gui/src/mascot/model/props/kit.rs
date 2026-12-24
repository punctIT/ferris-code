use glam::{Mat3, Mat4, Quat, Vec3, vec3};

use crate::mascot::model::scene::rig::{MeshKind, Part, limb, normal_matrix};
use crate::mascot::model::shapes::material::Material;
use crate::mascot::motion::math::nrm;

pub struct Kit<'a> {
    parts: &'a mut Vec<Part>,
    blobs: &'a mut Vec<[f32; 4]>,
    frame: Mat4,
    size: f32,
    clock: f32,
}

impl<'a> Kit<'a> {
    pub fn new(
        parts: &'a mut Vec<Part>,
        blobs: &'a mut Vec<[f32; 4]>,
        frame: Mat4,
        size: f32,
        clock: f32,
    ) -> Self {
        Self {
            parts,
            blobs,
            frame: frame * Mat4::from_scale(Vec3::splat(size)),
            size,
            clock,
        }
    }

    fn point(&self, v: Vec3) -> Vec3 {
        self.frame.transform_point3(v)
    }

    fn dir(&self, v: Vec3) -> Vec3 {
        nrm(self.frame.transform_vector3(v))
    }

    pub(super) fn mesh(&mut self, mesh: MeshKind, local: Mat4, mat: Material) {
        let model = self.frame * local;
        self.parts.push(Part {
            normal: normal_matrix(model),
            phase: self.clock,
            ..Part::plain(mesh, model, mat)
        });
    }

    pub(super) fn ball(&mut self, c: Vec3, r: Vec3, mat: Material) {
        let local = Mat4::from_translation(c) * Mat4::from_scale(r);
        self.mesh(MeshKind::Sphere, local, mat);
    }

    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, mat: Material) {
        self.strip(a, b, [r0, r1], Vec3::Z, 1.0, 0.0, mat);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn strip(
        &mut self,
        a: Vec3,
        b: Vec3,
        r: [f32; 2],
        flat_axis: Vec3,
        flat: f32,
        bend: f32,
        mat: Material,
    ) {
        let (a, b, axis) = (self.point(a), self.point(b), self.dir(flat_axis));
        let (r0, r1) = (r[0] * self.size, r[1] * self.size);
        limb(self.parts, a, b, r0, r1, axis, flat, mat, bend);
    }

    pub(super) fn slab(&mut self, c: Vec3, half: Vec3, round: f32, turn: Quat, mat: Material) {
        let m = self.frame * Mat4::from_rotation_translation(turn, c);
        let rot = Mat3::from_cols(
            nrm(m.x_axis.truncate()),
            nrm(m.y_axis.truncate()),
            nrm(m.z_axis.truncate()),
        );
        let model = Mat4::from_translation(m.w_axis.truncate()) * Mat4::from_mat3(rot);
        let limb = (half * self.size).extend(round * self.size).to_array();
        self.parts.push(Part {
            limb: Some(limb),
            phase: self.clock,
            ..Part::plain(MeshKind::Slab, model, mat)
        });
    }

    pub(super) fn block(&mut self, c: Vec3, half: Vec3, round: f32, mat: Material) {
        self.slab(c, half, round, Quat::IDENTITY, mat);
    }

    pub(super) fn drum(&mut self, c: Vec3, axis: Vec3, r: f32, h: f32, mat: Material) {
        let turn = Quat::from_rotation_arc(Vec3::Y, nrm(axis));
        let local = Mat4::from_scale_rotation_translation(vec3(r, h / 2.0, r), turn, c);
        self.mesh(MeshKind::Drum, local, mat);
    }

    pub(super) fn arch(&mut self, c: Vec3, turn: Quat, r: Vec3, mat: Material) {
        let local = Mat4::from_scale_rotation_translation(r, turn, c);
        self.mesh(MeshKind::Arch, local, mat);
    }

    pub(super) fn shadow(&mut self, c: Vec3, r: f32, strength: f32) {
        let p = self.point(c);
        let fade = (1.0 - p.y * 1.4).clamp(0.0, 1.0);
        if fade > 0.0 {
            self.blobs.push([
                p.x,
                p.z,
                r * self.size,
                strength * fade * self.size.min(1.0),
            ]);
        }
    }
}
