//! Small, resolution-independent landscape for the release banner. All coordinates
//! are relative to the banner, including at fractional display scales. No idle loop.
use crate::intro::{blob, c, disc, fill, release_logo};
use gpui::{Bounds, Pixels, Window, linear_color_stop, linear_gradient};

pub(super) const WIDTH: f32 = 1440.;
pub(super) const HEIGHT: f32 = 222.;

pub(super) fn paint(bounds: Bounds<Pixels>, window: &mut Window) {
    let k = f32::from(bounds.size.width) / WIDTH;
    let (x, y) = (f32::from(bounds.left()), f32::from(bounds.top()));
    let at = |u: f32, v: f32| (x + k*u, y + k*v);
    let glow = |w: &mut Window, u, v, r, hex, alpha, blur| {
        let (x, y) = at(u, v);
        blob(w, x, y, k*r, c(hex, alpha), k*blur);
    };
    let dot = |w: &mut Window, u, v, r, hex, alpha| {
        let (x, y) = at(u, v);
        disc(w, x, y, k*r, c(hex, alpha));
    };
    let gradient = |top, bottom| linear_gradient(180., linear_color_stop(c(top, 1.), 0.), linear_color_stop(c(bottom, 1.), 1.));

    // Sky, the arc of the aurora, then a moon just above the ridge.
    glow(window, 1096., 186., 246., 0x00c999, 0.58, 115.);
    glow(window, 935., 111., 123., 0x0585af, 0.39, 115.);
    for i in 0..4 {
        let mut band = Vec::with_capacity(59);
        for j in 0..=56 {
            let u = 525. + j as f32 * 15.;
            let t = j as f32 / 56.;
            let v = 190. - t * 147. + (t*8. + i as f32*0.35).sin()*31. - i as f32 * 11.;
            band.push(at(u, v));
        }
        band.extend([at(1402., 0.), at(525., 0.)]);
        fill(window, &band, linear_gradient(195., linear_color_stop(c(0x6ceecb, 0.), 0.3), linear_color_stop(c(0x6ceecb, 0.13), 1.)));
    }
    for i in 0..58 {
        let u = 622. + ((i * 127 + i*i*27) % 770) as f32;
        let v = 8. + ((i * 71 + i*i*3) % 131) as f32;
        dot(window, u, v, 1.55 + (i%4) as f32 * 0.27, 0xe6fff4, 0.28 + (i%5) as f32 * 0.125);
    }
    for (u, v, size) in [(873., 56., 5.), (1005., 81., 3.), (1290., 48., 4.), (727., 126., 3.)] {
        glow(window, u, v, size, 0xc6fffc, 0.32, size * 1.5);
        let spark = [(0.,-1.5),(0.2,-0.2),(1.,0.),(0.2,0.2),(0.,1.5),(-0.2,0.2),(-1.,0.),(-0.2,-0.2)];
        fill(window, &spark.map(|(dx,dy)| at(u + size*dx, v + size*dy)), c(0xe8fffd, 0.94));
    }
    glow(window, 1134., 118., 94., 0x98ffc4, 0.58, 90.);
    glow(window, 1134., 118., 59., 0xcdffcd, 0.47, 42.);
    dot(window, 1134., 118., 57., 0xcaffdd, 0.98);
    dot(window, 1134., 118., 54., 0xf0ffe0, 0.76);

    // Three silhouettes frame a narrow inlet. The shape is fixed so changing
    // pages never shifts the scene or the title over it.
    let ridge = |w: &mut Window, points: &[(f32,f32)], top, bottom| {
        let mut shape: Vec<_> = points.iter().map(|&(u,v)| at(u,v)).collect();
        shape.push(at(points.last().unwrap().0, HEIGHT));
        shape.push(at(points[0].0, HEIGHT));
        fill(w, &shape, gradient(top, bottom));
    };
    ridge(window, &[(635.,179.),(783.,142.),(826.,150.),(950.,87.),(978.,106.),(996.,103.),(1064.,142.),
        (1102.,127.),(1142.,140.),(1210.,99.),(1236.,111.),(1306.,64.),(1379.,106.),(1440.,76.)], 0x279f95,0x105963);
    ridge(window, &[(508.,198.),(719.,131.),(754.,137.),(843.,101.),(887.,132.),(921.,136.),(988.,168.),
        (1028.,144.),(1067.,165.),(1114.,152.),(1150.,165.),(1235.,132.),(1285.,104.),(1306.,112.),
        (1384.,73.),(1440.,88.)], 0x136366,0x0b394b);
    fill(window, &[at(830.,168.), at(1400.,168.), at(1400.,HEIGHT),at(830.,HEIGHT)], gradient(0x41c7ae,0x143448));
    for i in 0..18 {
        let u = 1134. + ((i * 43) % 63 - 31) as f32;
        let v = 169. + i as f32 * 2.9;
        let width = (i*17%45 + 7) as f32;
        fill(window, &[at(u-width, v),at(u+width, v),at(u+width*0.55, v+1.5),at(u-width*0.7, v+1.5)],
            c(0xd5ffdc, 0.74 - i as f32 * 0.032));
    }
    ridge(window, &[(450.,205.),(646.,185.),(732.,161.),(778.,145.),(872.,154.),(924.,173.),
        (1003.,177.),(1087.,188.),(991.,193.),(1034.,206.),(1090.,222.)],0x0e424b,0x101f2c);
    ridge(window, &[(1170.,222.),(1239.,205.),(1285.,201.),(1197.,187.),(1245.,174.),(1293.,160.),
        (1344.,129.),(1385.,126.),(1440.,102.)],0x0d3b42,0x0e1c29);
    // Evergreen silhouettes along the two nearest shores.
    for i in 0..59 {
        let (u, v, h) = if i < 29 {
            let u = 760. + i as f32 * 7.6;
            (u, 158. + (u-760.) * 0.12, 13. + (i*41%31) as f32 * (982. - u) / 221.)
        } else {
            let u = 1262. + (i-29) as f32 * 6.;
            (u, 186. - (u-1262.) * 0.40, 15. + (i*29%42) as f32 * (u-1254.) / 175.)
        };
        let pine = [(0.,-1.),(0.13,-0.56),(0.065,-0.59),(0.2,-0.29),(0.12,-0.34),(0.25,0.),
            (-0.25,0.),(-0.12,-0.34),(-0.2,-0.29),(-0.065,-0.59),(-0.13,-0.56)];
        fill(window, &pine.map(|(dx,dy)| at(u+h*dx,v+h*dy)), c(0x0c343e, 1.));
    }
    let (lx, ly) = at(82., 67.);
    release_logo(window, lx, ly, 42.*k);
}
