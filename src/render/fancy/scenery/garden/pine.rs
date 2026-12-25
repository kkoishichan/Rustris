//! An old pine, as they are grown in gardens: its boughs are flat, like clouds.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::View;
use super::boughs::{Clump, Tree};

const NEEDLES: Rgb = Rgb::hex(0x3f7a5c);
const BARK: Rgb = Rgb::hex(0x74604e);

/// Its trunk, which comes last, and its boughs. The tree is as high as 1, and its foot is at 0.
const BOUGHS: [&[[f32; 3]]; 6] = [
    &[[0.03, 0.4, 0.04], [-0.14, 0.45, 0.03], [-0.34, 0.52, 0.02]],
    &[[0.02, 0.46, 0.04], [0.18, 0.48, 0.03], [0.34, 0.54, 0.02]],
    &[
        [-0.02, 0.62, 0.03],
        [-0.16, 0.69, 0.025],
        [-0.3, 0.72, 0.02],
    ],
    &[[0.0, 0.66, 0.03], [0.14, 0.7, 0.025], [0.26, 0.74, 0.02]],
    &[
        [0.04, 0.78, 0.025],
        [-0.08, 0.85, 0.02],
        [-0.14, 0.87, 0.015],
    ],
    &[
        [0.0, 0.0, 0.09],
        [0.05, 0.18, 0.075],
        [0.05, 0.4, 0.06],
        [-0.03, 0.62, 0.045],
        [0.05, 0.82, 0.03],
        [0.04, 0.92, 0.02],
    ],
];
/// Pads of needles on them: the middle of each, and how far it reaches to both sides.
const PADS: [[f32; 3]; 15] = [
    [0.3, 0.42, 0.12],
    [0.42, 0.56, 0.12],
    [0.26, 0.58, 0.15],
    [0.08, 0.57, 0.13],
    [-0.12, 0.56, 0.13],
    [-0.28, 0.57, 0.14],
    [-0.42, 0.53, 0.11],
    [0.32, 0.75, 0.11],
    [0.18, 0.77, 0.13],
    [-0.02, 0.75, 0.12],
    [-0.2, 0.76, 0.14],
    [-0.35, 0.73, 0.1],
    [-0.14, 0.9, 0.1],
    [0.12, 0.9, 0.13],
    [0.03, 0.97, 0.12],
];
/// Every pad consists of three clumps, so that it is thinner at its ends: how far each is to the right,
/// and how large it is.
const CLUMPS: [[f32; 2]; 3] = [[-0.6, 0.55], [0.62, 0.5], [0.0, 0.85]];

impl View {
    pub(super) fn pine(&mut self, tree: &Tree) {
        let Look {
            night, ink, glow, ..
        } = self.look;
        let light = self.light();
        self.boughs(
            tree,
            &BOUGHS,
            &[0, 0, 1, 2].map(|side| light.on(BARK, side)),
        );
        let [shade, middle, bright] = [0, 1, 2].map(|side| light.on(NEEDLES, side));
        let tones = [
            night.mix(ink, 0.62),
            shade,
            middle.mix(bright, 0.35),
            bright.mix(glow, 0.35),
        ];
        for (i, [right, up, wide]) in (0..).zip(PADS) {
            for (part, [shift, size]) in (0..).zip(CLUMPS) {
                let reach = size * wide * tree.height;
                let clump = Clump {
                    seed: 300 + 13 * i + part,
                    middle: tree
                        .place([right + shift * wide, up - 0.1 * (1.0 - size) * size * wide]),
                    reach: [reach, 0.5 * reach, 0.27 * reach],
                    rough: 0.8,
                };
                self.clump(&clump, |_, _, side| Some(tones[side]));
            }
        }
    }
}
