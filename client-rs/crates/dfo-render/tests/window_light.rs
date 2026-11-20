//! src/render/windowLight.js held to the JS: every expected number below was printed by node running the JS on the same
//! inputs (`node client-rs/conformance/render/window-light.pins.mjs` from the repo root). The WGSL block is
//! validated by naga, and drawn on a GPU against its CPU twin.

use dfo_render::window_light::*;

fn fnv(b: impl IntoIterator<Item = u8>) -> u64 {
    b.into_iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ x as u64).wrapping_mul(0x100000001b3))
}

fn f32h(a: &[f32]) -> u64 {
    fnv(a.iter().flat_map(|v| v.to_le_bytes()))
}

fn fr<const N: usize>(a: [f64; N]) -> [f64; N] {
    a.map(|x| f64::from(x as f32))
}

fn mask_at(u: f64, v: f64) -> f64 {
    (u * 0.5 + v * 0.25).clamp(0.0, 1.0)
}

fn atten(d: f64, r: f64) -> f64 {
    let a = (1.0 - d / r).clamp(0.0, 1.0);
    a * a
}

const M: [f64; 16] = [0.8, 0.0, 0.6, 0.0, 0.0, 1.0, 0.0, 0.0, -0.6, 0.0, 0.8, 0.0, 10.0, 0.0, -5.0, 1.0];
const BOX: [f64; 4] = [0.1, 0.2, 0.9, 0.85];

fn cand() -> Cand {
    Cand {
        d: 0.0,
        ap: fr([3.0, 1.0, -6.0, 0.5, 4.0, 2.0, 0.0, 0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0]),
        m: fr(M),
        nrm: [0.6, 0.0, 0.8],
        curtains: Some([0.3, 0.7]),
        mask: "a".into(),
    }
}

fn as64(a: &[f32]) -> Vec<f64> {
    a.iter().map(|&v| f64::from(v)).collect()
}

#[test]
fn a_lamp_light_is_written_as_js() {
    let l = lamp_light(&cand(), BOX, 5, [1.0, 0.8, 0.5], 0.75).unwrap();
    let mut rec = [0f32; WL_FLOATS];
    write_window_light(&mut rec, 0, &l);
    // node: writeWindowLight of _lampLight (curtains [0.3, 0.7], lamp [1, 0.8, 0.5], fade 0.75, layer 5)
    let want = [
        3.5999999046325684,
        1.8125,
        -4.800000190734863,
        12.0,
        0.9999999403953552,
        0.0,
        0.75,
        0.5,
        0.0,
        0.6153846383094788,
        0.0,
        0.5249999761581421,
        0.6000000238418579,
        0.0,
        0.800000011920929,
        0.4000000059604645,
        2.5199997425079346,
        3.075000047683716,
        -6.240000247955322,
        0.6499999761581421,
        0.824999988079071,
        0.6600000262260437,
        0.4124999940395355,
        5.0,
        0.19499999284744263,
        0.15600000321865082,
        0.09749999642372131,
        1.690000057220459,
    ];
    assert_eq!(as64(&rec), want);
    let b = window_light_box(&l, true, true).map(|x| f64::from(x as f32));
    let want_box = [
        6.659999847412109,
        -0.5562499761581421,
        -0.7200000882148743,
        4.800000190734863,
        0.0,
        -3.5999999046325684,
        0.0,
        8.368749618530273,
        0.0,
        3.059999942779541,
        0.0,
        4.079999923706055,
    ];
    assert_eq!(b, want_box);
    let pts = [[9.0, 1.0, -2.0], [12.0, 0.2, 2.0], [8.0, 0.0, 1.0], [10.0, 3.0, -8.0]];
    let want_at = [
        [0.011805972228586802, 0.009444778294644563, 0.005902986114293401],
        [0.0; 3],
        [0.004785383833114755, 0.0038283072739326096, 0.0023926919165573775],
        [0.0; 3],
    ];
    for (p, w) in pts.iter().zip(want_at) {
        assert_eq!(window_light_at(&rec, *p, [0.0, 1.0, 0.0], mask_at, atten), w, "at {p:?}");
    }
}

#[test]
fn a_sun_light_is_written_as_js() {
    let c = cand();
    let l =
        sun_light(&c, BOX, 5, Some([-0.5, 0.6, -0.62]), 0.9, 0.3, Some([1.0, 0.9, 0.7]), [0.3, 0.4, 0.6], false, 1.0)
            .unwrap();
    let mut rec = [0f32; WL_FLOATS];
    write_window_light(&mut rec, 0, &l);
    assert_eq!(f32h(&rec), 0x740a279befb3e10);
    let b = window_light_box(&l, l.beam, true).map(|x| f64::from(x as f32));
    let want_box = [
        9.603489875793457,
        -3.25272536277771,
        3.20465350151062,
        4.800000190734863,
        0.0,
        -3.5999999046325684,
        0.0,
        11.065225601196289,
        0.0,
        6.003490447998047,
        0.0,
        8.004653930664062,
    ];
    assert_eq!(b, want_box);
    let at = window_light_at(&rec, [5.1, 0.0, -2.94], [0.0, 1.0, 0.0], mask_at, atten);
    assert_eq!(at, [0.2089846114739368, 0.18947612439326197, 0.15045913740046146]);
}

fn row_scene() -> (Vec<f64>, Tiles) {
    let n = 6;
    let mut ap = vec![];
    for j in 0..n {
        let tx = if j < 4 { j } else { j + 3 } as f64;
        let u1 = if j == 5 { 0.5 } else { 1.0 };
        ap.extend(fr([
            tx,
            1.0,
            -6.0 + 2.0 * tx,
            0.5,
            4.0,
            2.0,
            0.0,
            0.0,
            0.0,
            2.5,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            u1,
            1.0,
        ]));
    }
    let t = Tiles {
        street: vec![true, false, true, true, true, true],
        curtains: vec![false, false, true, false, false, false],
        nrm: (0..n).flat_map(|_| [0.0, 0.0, 1.0]).collect(),
        cent: (0..n * 3).map(|i| i as f64 * 0.1).collect(),
    };
    (ap, t)
}

#[test]
fn rows_group_and_light_as_js() {
    let (ap, t) = row_scene();
    let rows = cell_rows(&ap, 0, &t);
    // node: cellRows -> [[5],59050,true],[[0,1,2,3],236242,true],[[4],59050,true]
    let got: Vec<_> = rows.iter().map(|r| (r.js.clone(), r.states, r.lit)).collect();
    assert_eq!(got, vec![(vec![5], 59050.0, true), (vec![0, 1, 2, 3], 236242.0, true), (vec![4], 59050.0, true)]);
    let row = &rows[1];
    let r = row_record(row, &ap[0..WL_REC], &fr(M), BOX, [0.6, 0.0, 0.8], [0.0, 0.1, 0.2]).unwrap();
    let want = [
        3.5999999046325684,
        1.8125,
        -4.800000190734863,
        12.0,
        0.4999999701976776,
        0.0,
        0.375,
        0.5,
        0.0,
        0.6153846383094788,
        0.0,
        0.5249999761581421,
        0.6000000238418579,
        0.0,
        0.800000011920929,
        0.800000011920929,
        2.5199997425079346,
        3.075000047683716,
        -6.240000247955322,
        0.6499999761581421,
        1.600000023841858,
        0.0,
        1.2000000476837158,
        0.0,
        -3.5999999046325684,
        -1.712499976158142,
        5.0,
        236242.0,
    ];
    assert_eq!(as64(&r.rec), want);
    let want_box = [
        9.059999465942383,
        -3.049999952316284,
        1.0799999237060547,
        4.661333084106445,
        0.0,
        -3.496000051498413,
        0.0,
        5.875,
        0.0,
        3.059999942779541,
        0.0,
        4.079999923706055,
    ];
    assert_eq!(as64(&r.box_), want_box);
    assert_eq!((r.ha, r.pu), (2.826666569709778, 2.000000047683716));
    let frame = [14.0, 1.6, 6.0, 3.0, 1.1, 0.9, 0.5, 40.0];
    let want_at = [
        [0.0011381358250791107, 0.0009312020387010905, 0.0005173344659450503],
        [0.010252630348979483, 0.008388515740074123, 0.004660286522263401],
        [0.009414739749130194, 0.007702968885651976, 0.0042794271586955425],
    ];
    for (p, w) in [[9.0, 0.0, 2.0], [12.0, 0.0, 4.0], [7.0, 0.5, 1.0]].iter().zip(want_at) {
        assert_eq!(window_row_at(&r.rec, frame, *p, [0.0, 1.0, 0.0], mask_at, atten), w, "row at {p:?}");
    }
}

fn mask_colors() -> Vec<u8> {
    let (w, h) = (8, 6);
    let mut c = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            c[i] = if x > 1 && x < 6 && y > 0 && y < 5 && x != 4 { 255 } else { 0 };
            c[i + 3] = if (x + y) % 3 != 0 { 255 } else { 0 };
        }
    }
    c
}

#[test]
fn masks_and_laws_as_js() {
    let c = mask_colors();
    let m = Mask { width: 8, height: 6, colors: &c };
    assert_eq!(mask_box_of(&m), Some([0.25, 0.16666666666666666, 0.75, 0.8333333333333334]));
    assert_eq!(fnv(mask_layer_of(&m, false)), 0xe7ba2fd45bf23505);
    assert_eq!(fnv(mask_layer_of(&m, true)), 0x8dd00253555cb7e5);
    assert_eq!(fnv(holes_of(&c)), 0x29ccc317961f21e5);
    let o = |y: f64| Outside {
        sun_dir: [0.0, y, 0.0],
        sun_color: [0.0; 3],
        sun_scale: 1.0,
        moon_dir: [0.0; 3],
        moon_color: [0.0; 3],
        moon_scale: 0.0,
        sky: [0.0; 3],
    };
    let share: Vec<f64> = [0.0, 0.01, 0.05, 0.1, 0.2].iter().map(|&y| wl_day_share(Some(&o(y)))).collect();
    assert_eq!(share, [0.0, 0.012740740740740742, 0.2592592592592593, 0.7407407407407408, 1.0]);
    assert_eq!(wl_glow_gain(0.3), 0.22);
    let fade: Vec<f64> = [10.0, 57.6, 60.0, 72.0, 80.0].iter().map(|&d| wl_fade(d, 72.0)).collect();
    assert_eq!(fade, [1.0, 1.0, 0.8333333333333335, 0.0, 0.0]);
    assert_eq!(WL_ROW_CURTAIN, [0.25, 0.75]);
    assert_eq!(wl_kind_for(Some(Kind::Street), LightMode::Day, true), None);
    assert_eq!(wl_kind_for(Some(Kind::Inside), LightMode::Day, true), Some(Kind::Inside));
    assert_eq!(wl_kind_for(Some(Kind::Inside), LightMode::Off, true), None);
}

const PROJ: [f64; 16] = [
    -0.8222039702314325,
    0.0,
    0.0,
    0.0,
    0.0,
    1.4616959470781021,
    0.0,
    0.0,
    0.0,
    0.0,
    -1.0002000200020003,
    -1.0,
    0.0,
    0.0,
    -0.10001000100010002,
    0.0,
];
const VIEW: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.6, 0.0, 1.0];

fn frame_cands(take: usize) -> Vec<Cand> {
    (0..take)
        .map(|i| {
            let f = i as f64;
            let ang = f * 0.37;
            Cand {
                d: 3.0 + f * 0.55,
                ap: fr([
                    (i % 5) as f64,
                    1.0,
                    -1.0 + (i % 7) as f64 * 0.5,
                    0.5 + (i % 3) as f64,
                    -f * 0.6,
                    1.5,
                    0.0,
                    0.0,
                    0.0,
                    2.0,
                    0.0,
                    0.0,
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    1.0,
                ]),
                m: fr([
                    ang.cos(),
                    0.0,
                    ang.sin(),
                    0.0,
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    -ang.sin(),
                    0.0,
                    ang.cos(),
                    0.0,
                    f * 0.2,
                    0.0,
                    -f * 0.3,
                    1.0,
                ]),
                nrm: [ang.sin(), 0.0, ang.cos()],
                curtains: if i % 4 == 0 { Some([0.3, 0.6]) } else { None },
                mask: if i % 2 == 1 { "a" } else { "b" }.into(),
            }
        })
        .collect()
}

fn grid_hash(f: &WindowLightFrame) -> u64 {
    fnv(f.space.grid.iter().flat_map(|v| v.to_le_bytes()))
}

#[test]
fn frames_pack_as_js() {
    let mut w = WindowLightFrame::default();
    let c = mask_colors();
    let m = Mask { width: 8, height: 6, colors: &c };
    w.masks.add("a", &m, false);
    w.masks.add("b", &m, true);
    let fin = |now, take, kind, lamp| FrameIn {
        kind,
        eye: [0.0, 1.6, 0.0],
        view: &VIEW,
        proj: &PROJ,
        now,
        lamp,
        shadows: true,
        day_only: true,
        cands: frame_cands(take),
        far: vec![],
    };
    // node: WindowLightPass.frame on a stubbed GL, its pending cells handed these candidates; street frames are not
    // Day only in the JS run, so pass day_only false for them
    let want = [
        (126, 0x52483b4b8b73921bu64, 0x1d1d3041966f7800u64, 33884, 0xe4916bba7db5af8au64),
        (40, 0x4f360d3fe31724c8, 0xdd2f07798a67c00c, 30048, 0x3b37458b41219c13),
        (126, 0x52483b4b8b73921b, 0x1d1d3041966f7800, 33884, 0xe4916bba7db5af8a),
    ];
    for ((now, take), (n, data, boxes, total, grid)) in
        [(1000.0, 150), (1100.0, 40), (1400.0, 150)].into_iter().zip(want)
    {
        let mut f = fin(now, take, Kind::Street, Some([1.0, 0.8, 0.5]));
        f.day_only = false;
        assert_eq!(w.frame(f), n, "frame at {now}");
        let boxes32: Vec<f32> = w.boxes[..n * 12].iter().map(|&x| x as f32).collect();
        assert_eq!((f32h(&w.data[..n * WL_FLOATS]), f32h(&boxes32)), (data, boxes), "frame at {now}");
        assert_eq!((w.space.total, grid_hash(&w)), (total, grid), "frame at {now}");
        let far: Vec<f64> = as64(&w.far_data[WL_FAR_MAX * WL_FLOATS..WL_FAR_MAX * WL_FLOATS + 8]);
        assert_eq!(
            far,
            [0.0, 1.600000023841858, 0.0, 72.0, 1.100000023841858, 0.8799999952316284, 0.550000011920929, 160.0]
        );
    }
    w.outside = Some(Outside {
        sun_dir: [-0.4, 0.5, -0.77],
        sun_color: [1.0, 0.9, 0.8],
        sun_scale: 0.8,
        moon_dir: [0.0, 1.0, 0.0],
        moon_color: [0.5, 0.5, 0.7],
        moon_scale: 0.2,
        sky: [0.3, 0.4, 0.6],
    });
    assert_eq!(w.frame(fin(2000.0, 90, Kind::Inside, None)), 90);
    let boxes32: Vec<f32> = w.boxes[..90 * 12].iter().map(|&x| x as f32).collect();
    assert_eq!((f32h(&w.data[..90 * WL_FLOATS]), f32h(&boxes32)), (0xc3a5e87d828c1739, 0x87c496530bcdfc9d));
    assert_eq!((w.space.total, grid_hash(&w)), (35988, 0xaeeadec34d52a355));
}

#[test]
fn the_block_validates() {
    let lit = window_light_wgsl(3, WL_CLASSIC_ATTEN, true);
    let src = format!(
        "{lit}\n@fragment fn main(@builtin(position) p: vec4<f32>, @location(0) wp: vec3<f32>) \
         -> @location(0) vec4<f32> {{\n  let up = vec3<f32>(0.0, 1.0, 0.0);\n  \
         return vec4<f32>(win_lit(wp, up, 0.0, 1.0, p.xy) + win_glint(wp, up, up, 32.0, 0.0), 1.0);\n}}\n"
    );
    let module = wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    wgpu::naga::valid::Validator::new(
        wgpu::naga::valid::ValidationFlags::all(),
        wgpu::naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
}

/// The block on a GPU: one lamp light, every cell of its band listing it and an all-glass mask, drawn at a point the
/// CPU twin lights: the WGSL's answer is the twin's. Skips without an adapter unless `DFO_REQUIRE_GPU`.
#[test]
fn the_block_lights_on_a_gpu_as_its_twin() {
    let g = match dfo_render::Gpu::headless() {
        Ok(g) => g,
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => return eprintln!("skip: {e}"),
    };
    let (device, queue) = (&g.device, &g.queue);
    let mut w = WindowLightFrame::default();
    let glass = vec![255u8; 4 * 4 * 4];
    w.masks.add("a", &Mask { width: 4, height: 4, colors: &glass }, false);
    let layer = w.masks.resident("a", 1.0).unwrap();
    let l = lamp_light(&cand(), [0.0, 0.0, 1.0, 1.0], layer, [1.0, 0.8, 0.5], 1.0).unwrap();
    write_window_light(&mut w.data, 0, &l);
    w.count = 1;
    for c in 0..w.space.grid.len() / 2 {
        w.space.grid[c * 2] = 0;
        w.space.grid[c * 2 + 1] = 1;
    }
    w.space.list[0] = 0;
    w.space.rows = 1;
    let gpu = WindowLightGpu::new(device);
    gpu.upload(queue, &mut w, win_ctl(1, [0.0, 0.0, 8.0, 8.0], [0.0, 0.0, 0.0, 5.0]));
    let p = [9.0f32, 1.0, -2.0];
    let src = format!(
        "{}\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{\n  \
         return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);\n}}\n\
         @fragment fn fs(@builtin(position) q: vec4<f32>) -> @location(0) vec4<f32> {{\n  \
         return vec4<f32>(win_lit(vec3<f32>({:?}, {:?}, {:?}), vec3<f32>(0.0, 1.0, 0.0), 0.0, 1.0, q.xy), 1.0);\n}}\n",
        window_light_wgsl(0, WL_CLASSIC_ATTEN, false),
        p[0],
        p[1],
        p[2]
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&gpu.layout)],
        immediate_size: 0,
    });
    let format = wgpu::TextureFormat::Rgba32Float;
    let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let size = wgpu::Extent3d { width: 8, height: 8, depth_or_array_layers: 1 };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256 * 8,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipe);
        pass.set_bind_group(0, &gpu.group, &[]);
        pass.draw(0..3, 0..1);
    }
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: Some(8) },
        },
        size,
    );
    queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).unwrap();
    let data = slice.get_mapped_range().unwrap();
    let px: &[f32] = bytemuck::cast_slice(&data[256 * 4 + 16 * 4..256 * 4 + 16 * 4 + 16]);
    let want = window_light_at(&w.data, p.map(f64::from), [0.0, 1.0, 0.0], |_, _| 1.0, atten);
    assert!(want[0] > 1e-3, "the twin lights the point: {want:?}");
    for i in 0..3 {
        assert!((f64::from(px[i]) - want[i]).abs() < 1e-4 * want[i].max(1.0), "{px:?} vs {want:?}");
    }
}
