//! Original procedural waterfront illustration for the launcher's cached home background.
//! No runtime asset downloads or title files.
use image::{Rgba, RgbaImage};

type Color = [u8; 3];
type Pt = (f32, f32);
fn mix(a: Color, b: Color, f: f32) -> Color {
    let f = f.clamp(0., 1.);
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * f).round() as u8)
}
struct Scene {
    img: RgbaImage,
    sx: f32,
    sy: f32,
    seed: u32,
}
impl Scene {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let x0 = (x * self.sx).round() as u32;
        let y0 = (y * self.sy).round() as u32;
        let x1 = (((x + w) * self.sx).round() as u32).min(self.img.width());
        let y1 = (((y + h) * self.sy).round() as u32).min(self.img.height());
        for j in y0..y1 {
            for i in x0..x1 {
                self.img.put_pixel(i, j, Rgba([c[0], c[1], c[2], 255]));
            }
        }
    }
    fn stroke(&mut self, a: Pt, b: Pt, w: f32, c: Color) {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let n = (dx.abs() * self.sx).max(dy.abs() * self.sy).ceil().max(1.) as usize;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            self.rect(a.0 + dx * f - w * 0.5, a.1 + dy * f - w * 0.5, w, w, c);
        }
    }
    fn palm(&mut self, x: f32, y: f32, scale: f32, lean: f32, c: Color) {
        for i in 0..350 {
            let t = i as f32 / 350.;
            let u = x + lean * t * (1.6 - 0.6 * t);
            self.rect(
                u - 4. * scale * (1. + t),
                y + t * 350.,
                scale * (8. + 8. * t),
                1.2,
                c,
            );
        }
        for k in 0..17 {
            let angle = k as f32 * 2.39996;
            let reach = scale * angle.cos() * (110. + self.rand() * 74.);
            let lift = scale * (15. + 92. * angle.sin());
            let droop = scale * (48. + self.rand() * 70.);
            let at = |t: f32| (x + reach * t, y - lift * t * (2. - t) + droop * t * t);
            for i in 0..65 {
                let t = i as f32 / 65.;
                let a = at(t);
                self.stroke(a, at(t + 1. / 65.), scale * (3.8 - 3. * t), c);
                let len = scale
                    * (9. + (t * std::f32::consts::PI).sin() * 30.)
                    * (0.45 + self.rand() * 0.8);
                let side = if i % 2 == 0 { 1. } else { -0.58 };
                let tip = (
                    a.0 + reach * 0.115 + side * len * 0.35,
                    a.1 + len * (0.8 + side * 0.25),
                );
                let mid = ((a.0 + tip.0) * 0.5, (a.1 + tip.1) * 0.5 - 5. * scale);
                self.stroke(a, mid, scale * 2.4, c);
                self.stroke(mid, tip, scale * 1.1, c);
            }
        }
    }
}
pub(super) fn panorama(width: u32, height: u32) -> RgbaImage {
    if width == 0 || height == 0 {
        return RgbaImage::new(width, height);
    }
    let w = width.clamp(1776, 3552);
    let h = (w * 310 / 1184).max(1);
    let mut s = Scene {
        img: RgbaImage::new(w, h),
        sx: w as f32 / 1184.,
        sy: h as f32 / 310.,
        seed: 18351,
    };
    let sky = [
        [45, 32, 80],
        [117, 65, 122],
        [222, 103, 129],
        [255, 173, 112],
        [255, 199, 134],
    ];
    for j in 0..h {
        let y = j as f32 / s.sy;
        let t = (y / 224. * 4.).min(3.999);
        let n = t as usize;
        let row = mix(sky[n], sky[n + 1], t.fract());
        let sea = mix([165, 79, 111], [31, 30, 64], (y - 224.) / 85.);
        let rip = (s.rand() - 0.5) * 50.;
        for i in 0..w {
            let x = i as f32 / s.sx;
            let dx = x - 839.;
            let d = (dx * dx + (y - 138.).powi(2)).sqrt();
            let mut c = if y < 224. {
                let a = mix(row, [255, 161, 95], 0.42 * (1. - d / 238.));
                mix(
                    a,
                    mix([255, 243, 183], [255, 148, 102], (y - 82.) / 116.),
                    (57. - d) * 2.,
                )
            } else {
                mix(sea, [255, 169, 98], (1. - (dx + rip).abs() / 90.) * 0.53)
            };
            let grain = (s.rand() - 0.5) * 6.;
            for v in &mut c {
                *v = (*v as f32 + grain).clamp(0., 255.) as u8;
            }
            s.img.put_pixel(i, j, Rgba([c[0], c[1], c[2], 255]));
        }
    }
    for _ in 0..35 {
        let x = 380. + s.rand() * 790.;
        let y = 5. + s.rand() * 77.;
        s.rect(x, y, 0.9, 0.9, [234, 181, 176]);
    }
    for _ in 0..1850 {
        let x = 300. + s.rand() * 900.;
        let y = 225. + s.rand() * 85.;
        let len = 1. + s.rand() * 17.;
        let color = if (x - 836.).abs() < s.rand() * 77. {
            [255, 174, 110]
        } else {
            mix([111, 60, 101], [38, 27, 61], (y - 222.) / 91.)
        };
        s.rect(x, y, len, 0.6, color);
    }
    for layer in 0..3 {
        let mut x = 300.0_f32;
        while x < 1190. {
            let w = 7. + s.rand() * (17. + layer as f32 * 4.);
            let rise = if layer == 1 {
                95.
            } else if layer == 0 {
                60.
            } else {
                32.
            };
            let gap = ((x - 836.0_f32).abs() / 112.).clamp(0., 1.);
            let h = 6. + s.rand().powi(2) * rise * (0.16 + 0.84 * gap);
            let y = 223. - h;
            let c = mix(
                [[151, 79, 115], [69, 48, 90], [35, 31, 64]][layer],
                [36, 24, 59],
                s.rand() * 0.4,
            );
            s.rect(x, y, w, h + 2., c);
            s.rect(x + w * 0.15, y - 3., w * 0.59, 4., c);
            if h > 55. {
                s.rect(x + w * 0.44, y - 14., 1., 14., c);
                s.rect(x + w * 0.44, y - 14., 1.3, 1.6, [255, 131, 102]);
                s.rect(x + w - 1.5, y, 1.5, h, [224, 111, 113]);
            }
            for row in 0..((h - 1.) / 4.) as u32 {
                for col in 0..((w - 2.) / 4.) as u32 {
                    if s.rand() > 0.68 {
                        let light = mix([169, 102, 153], [255, 213, 140], s.rand());
                        s.rect(
                            x + 2. + col as f32 * 4.,
                            y + 2. + row as f32 * 4.,
                            1.8,
                            1.,
                            light,
                        );
                    }
                }
            }
            x += w + s.rand() * 4.;
        }
    }
    for i in 0..15 {
        let x = 433. + i as f32 * 53.;
        let arch = |x: f32| 234. - 8. * ((x - 845.) / 120.).cos();
        s.stroke((x, arch(x)), (x + 53., arch(x + 53.)), 3., [34, 26, 54]);
        s.rect(x, arch(x), 4., 11., [34, 26, 54]);
        s.rect(x + 2., arch(x) - 1.8, 1.9, 1.1, [255, 189, 122]);
    }
    for (x, y, r) in [
        (752., 80., 1.),
        (724., 89., 0.7),
        (742., 100., 0.55),
        (874., 54., 0.6),
    ] {
        for side in [-1., 1.] {
            s.stroke((x, y), (x + side * 5. * r, y - 3. * r), 1., [54, 32, 66]);
            s.stroke(
                (x + side * 5. * r, y - 3. * r),
                (x + side * 10. * r, y - 2. * r),
                0.8,
                [54, 32, 66],
            );
        }
    }
    s.palm(1008., 119., 0.68, 38., [40, 26, 57]);
    s.palm(1120., 46., 1.14, -48., [19, 18, 36]);
    s.palm(502., 56., 1.03, -108., [28, 22, 46]);
    for i in 0..w {
        let x = i as f32 / s.sx;
        let edge = 306. - (x - 910.).max(0.) * 0.22 - (610. - x).max(0.) * 0.19 - s.rand() * 7.;
        s.rect(x, edge, 1., 315. - edge, [19, 18, 34]);
    }
    for (i, j, pixel) in s.img.enumerate_pixels_mut() {
        let x = i as f32 / w as f32;
        let y = j as f32 / h as f32;
        let t = ((x - 0.08) / 0.56).clamp(0., 1.);
        let alpha = 0.90 * (1. - t * t * (3. - 2. * t)) + 0.18 * y * y;
        let c = mix([pixel[0], pixel[1], pixel[2]], [19, 18, 28], alpha);
        *pixel = Rgba([c[0], c[1], c[2], 255]);
    }
    image::imageops::resize(&s.img, width, height, image::imageops::FilterType::Triangle)
}
