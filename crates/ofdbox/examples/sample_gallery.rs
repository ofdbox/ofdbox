//! Generate OFD sample files that exercise the main GB/T 33190 features.
//!
//! Run with:
//!
//! ```text
//! cargo run -p ofdbox --example sample_gallery
//! cargo run -p ofdbox --example sample_gallery -- target/ofd-samples
//! ```
//!
//! The example writes one OFD per feature area plus a Markdown manifest.
//! Fonts are referenced by system font name and are not embedded.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use ofdbox::model::definition::{
    ColorArray, DeltaArray, PageArea, StArray, StBox, StId, StLoc, StPos, StRefId,
};
use ofdbox::model::page::{
    AxialShd, Border, Cap, CellContent, CgTransform, Clip, ClipArea, ClipContent, ClipPath,
    ClipText, Clips, Color, ColorKind, CompositeContent, CompositeObject, GouraudPoint, GouraudShd,
    GraphicObject, GraphicUnit, ImageContent, ImageObject, Join, LaGouraudPoint, LaGouraudShd,
    Layer, LayerType, MapType, Page, PageBlock, PageBlockObject, PageContent, PathContent,
    PathObject, PathRule, Pattern, PatternReflect, PatternRelativeTo, RadialShd, ShdSegment,
    TextCode, TextContent, TextObject,
};
use ofdbox::model::res::{
    Charset, ColorSpace, ColorSpaceType, ColorSpaces, CompositeGraphicUnit, CompositeGraphicUnits,
    DrawParam, DrawParams, Font, Fonts, MultiMedia, MultiMediaType, MultiMedias, Palette, Res,
    Resource,
};
use ofdbox::{ObjectContext, OfdFile, Stored};

const PAGE_WIDTH: f64 = 210.0;
const PAGE_HEIGHT: f64 = 297.0;

const SAMPLE_TEXT: &str = "OFD text: fonts, styles, directions, glyph transforms";
const SAMPLE_GRAPHICS: &str = "OFD graphics: paths, images, composites, page blocks";
const SAMPLE_COLOR: &str = "OFD color: gray, RGB, CMYK, alpha, gradients, pattern";
const SAMPLE_CLIP: &str = "OFD clip: paths, text, multiple areas, nested clips";

const IMAGE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0,
    0, 0, 114, 182, 13, 36, 0, 0, 0, 17, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 132,
    25, 96, 12, 0, 71, 202, 7, 249, 103, 89, 110, 183, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96,
    130,
];

fn main() -> Result<(), Box<dyn Error>> {
    let output_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/ofd-samples"));
    fs::create_dir_all(&output_dir)?;

    let mut manifest = String::from("# OFD sample gallery\n\n");
    manifest.push_str("| File | Features |\n| --- | --- |\n");

    let text_path = output_dir.join("01_text.ofd");
    let text = build_text_sample(&text_path)?;
    append_manifest(&mut manifest, &text_path, &text);

    let graphics_path = output_dir.join("02_graphics.ofd");
    let graphics = build_graphics_sample(&graphics_path)?;
    append_manifest(&mut manifest, &graphics_path, &graphics);

    let color_path = output_dir.join("03_color.ofd");
    let color = build_color_sample(&color_path)?;
    append_manifest(&mut manifest, &color_path, &color);

    let clip_path = output_dir.join("04_clip.ofd");
    let clip = build_clip_sample(&clip_path)?;
    append_manifest(&mut manifest, &clip_path, &clip);

    manifest.push_str("\nAll generated files are structural samples. Fonts are system references and are not embedded.\n");
    fs::write(output_dir.join("manifest.md"), manifest)?;

    println!("generated samples in {}", output_dir.display());
    Ok(())
}

fn append_manifest(manifest: &mut String, path: &Path, stats: &SampleStats) {
    manifest.push_str(&format!(
        "| `{}` | {} ({} top-level objects) |\n",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown"),
        stats.features,
        stats.objects
    ));
}

struct SampleStats {
    objects: usize,
    features: &'static str,
}

struct Sample {
    file: OfdFile,
    page: Stored<Page>,
}

impl Sample {
    fn create(doc_id: &str, title: &str) -> Result<Self, Box<dyn Error>> {
        let file = OfdFile::create()?;
        let mut ofd = file.ofd()?;
        let body = ofd
            .data
            .doc_bodies
            .first_mut()
            .ok_or("new OFD has no DocBody")?;
        body.doc_info.doc_id = doc_id.to_owned();
        body.doc_info.title = Some(title.to_owned());
        body.doc_info.creator = Some("OFDBox sample_gallery".to_owned());
        body.doc_info.creation_date = Some("2026-11-02".to_owned());
        body.doc_info.mod_date = Some("2026-11-02".to_owned());
        ofd.save()?;

        let area = page_area();
        let mut document = file.document(0)?;
        document.data.common_data.page_area = area.clone();
        document.data.common_data.max_unit_id = StId::new(5000);
        document.save()?;

        let page = Page {
            page_res: vec![StLoc::new("Res.xml")],
            area: Some(area),
            content: Some(PageContent { layers: Vec::new() }),
            ..Default::default()
        };
        let page = document.add_page(page)?;
        Ok(Self { file, page })
    }

    fn set_layers(&mut self, layers: Vec<Layer>) -> Result<(), Box<dyn Error>> {
        self.page.data.content = Some(PageContent { layers });
        self.page.save()?;
        Ok(())
    }

    fn write_resource(&self, resource: Res) -> Result<(), Box<dyn Error>> {
        let location = self.page.context().resolve(&StLoc::new("Res.xml"))?;
        let context = ObjectContext::child(self.page.context(), location.clone())?;
        Stored::new(resource, context, location).save()?;
        self.page.save()?;
        Ok(())
    }

    fn write_image(&self) -> Result<(), Box<dyn Error>> {
        let location = self
            .page
            .context()
            .resolve(&StLoc::new("Res/Image_1.png"))?;
        self.page
            .context()
            .write_entry(&location, IMAGE_PNG.to_vec())?;
        Ok(())
    }

    fn save(self, path: &Path) -> Result<(), Box<dyn Error>> {
        self.file.save(path)?;
        verify_sample(path)?;
        Ok(())
    }
}

fn verify_sample(path: &Path) -> Result<(), Box<dyn Error>> {
    let file = OfdFile::open(path)?;
    let document = file.document(0)?;
    let page = document.page("1")?;
    let _ = page.page_res()?;
    let layers = page
        .data
        .content
        .as_ref()
        .map_or(0, |content| content.layers.len());
    let objects = page
        .data
        .content
        .as_ref()
        .map(|content| content.layers.iter().map(|layer| layer.objects.len()).sum())
        .unwrap_or(0);
    println!(
        "verified {}: layers={}, objects={}",
        path.display(),
        layers,
        objects
    );
    Ok(())
}

fn page_area() -> PageArea {
    PageArea {
        physical_box: StBox::new(0.0, 0.0, PAGE_WIDTH, PAGE_HEIGHT),
        ..Default::default()
    }
}

fn graphic_unit(boundary: StBox) -> GraphicUnit {
    GraphicUnit {
        boundary,
        ..Default::default()
    }
}

fn text_code(text: &str, x: f64, y: f64) -> TextCode {
    TextCode {
        x: Some(x),
        y: Some(y),
        text: text.to_owned(),
        ..Default::default()
    }
}

fn text_object(id: u32, boundary: StBox, font: u32, size: f64, text: &str) -> TextObject {
    TextObject {
        id: StId::new(id),
        content: TextContent {
            graphic: graphic_unit(boundary),
            font: StRefId::new(font),
            size,
            fill_color: Some(solid_rgb(32, 36, 44, 255)),
            text_codes: vec![text_code(text, 0.0, size)],
            ..Default::default()
        },
    }
}

fn path_object(
    id: u32,
    boundary: StBox,
    data: &str,
    stroke: Option<Color>,
    fill: Option<Color>,
) -> PathObject {
    PathObject {
        id: StId::new(id),
        content: PathContent {
            graphic: graphic_unit(boundary),
            stroke_color: stroke,
            fill_color: fill,
            abbreviated_data: data.to_owned(),
            stroke: true,
            fill: true,
            rule: PathRule::NonZero,
        },
    }
}

fn rect_data(width: f64, height: f64) -> String {
    format!("M 0 0 L {width} 0 L {width} {height} L 0 {height} Z")
}

fn solid_rgb(red: u32, green: u32, blue: u32, alpha: i32) -> Color {
    Color {
        value: Some(ColorArray::new(vec![red, green, blue])),
        alpha,
        ..Default::default()
    }
}

fn space_color(color_space: u32, values: Vec<u32>, index: Option<i32>, alpha: i32) -> Color {
    Color {
        value: (!values.is_empty()).then(|| ColorArray::new(values)),
        index,
        color_space: Some(StRefId::new(color_space)),
        alpha,
        ..Default::default()
    }
}

fn gradient_color(kind: ColorKind) -> Color {
    Color {
        kind,
        ..Default::default()
    }
}

fn segment(position: Option<f64>, color: Color) -> ShdSegment {
    ShdSegment { position, color }
}

fn axial_gradient(start: StPos, end: StPos, colors: Vec<Color>) -> AxialShd {
    AxialShd {
        segments: colors
            .into_iter()
            .enumerate()
            .map(|(index, color)| segment(Some(index as f64), color))
            .collect(),
        map_type: MapType::Direct,
        map_unit: None,
        extend: 0,
        start_point: start,
        end_point: end,
    }
}

fn radial_gradient(center: StPos, colors: Vec<Color>) -> RadialShd {
    RadialShd {
        segments: colors
            .into_iter()
            .enumerate()
            .map(|(index, color)| segment(Some(index as f64), color))
            .collect(),
        map_type: MapType::Direct,
        map_unit: None,
        eccentricity: 0.0,
        angle: 0.0,
        start_point: center,
        start_radius: 0.0,
        end_point: center,
        end_radius: 80.0,
        extend: 0,
    }
}

fn gouraud_gradient(points: Vec<GouraudPoint>) -> GouraudShd {
    GouraudShd {
        points,
        back_color: None,
        extend: Some(0),
    }
}

fn gouraud_point(x: f64, y: f64, color: Color) -> GouraudPoint {
    GouraudPoint {
        x,
        y,
        edge_flag: None,
        color,
    }
}

fn la_gouraud_gradient(points: Vec<LaGouraudPoint>) -> LaGouraudShd {
    LaGouraudShd {
        points,
        back_color: None,
        vertices_per_row: 2,
        extend: Some(0),
    }
}

fn la_gouraud_point(x: f64, y: f64, color: Color) -> LaGouraudPoint {
    LaGouraudPoint {
        x: Some(x),
        y: Some(y),
        color,
    }
}

fn image_object(id: u32, boundary: StBox, resource_id: u32) -> ImageObject {
    ImageObject {
        id: StId::new(id),
        content: ImageContent {
            graphic: graphic_unit(boundary),
            resource_id: StRefId::new(resource_id),
            substitution: None,
            image_mask: None,
            border: Some(Border {
                color: Some(solid_rgb(0, 0, 0, 255)),
                line_width: 1.0,
                horizontal_corner_radius: 4.0,
                vertical_corner_radius: 4.0,
                dash_offset: 0.0,
                dash_pattern: None,
            }),
        },
    }
}

fn clip_path_content(boundary: StBox, data: &str) -> PathContent {
    PathContent {
        graphic: graphic_unit(boundary),
        stroke_color: None,
        fill_color: None,
        abbreviated_data: data.to_owned(),
        stroke: true,
        fill: true,
        rule: PathRule::NonZero,
    }
}

fn clip_from_path(boundary: StBox, data: &str) -> Clips {
    Clips {
        clips: vec![Clip {
            areas: vec![ClipArea {
                draw_param: None,
                ctm: None,
                content: ClipContent::Path(ClipPath {
                    content: clip_path_content(boundary, data),
                }),
            }],
        }],
    }
}

fn text_clip(content: TextContent) -> Clips {
    Clips {
        clips: vec![Clip {
            areas: vec![ClipArea {
                draw_param: None,
                ctm: None,
                content: ClipContent::Text(ClipText { content }),
            }],
        }],
    }
}

fn build_text_sample(path: &Path) -> Result<SampleStats, Box<dyn Error>> {
    let mut sample = Sample::create("sample-text", "OFDBox text sample")?;

    sample.write_resource(Res {
        base_loc: StLoc::new("."),
        resources: vec![Resource::Fonts(Fonts {
            fonts: vec![
                font(1, "SimSun", false, false),
                font(2, "Microsoft YaHei", true, false),
                font(3, "KaiTi", false, true),
                font(4, "Arial", true, true),
            ],
        })],
    })?;

    let mut objects = Vec::new();
    let mut title = text_object(
        100,
        StBox::new(15.0, 15.0, 180.0, 20.0),
        1,
        18.0,
        SAMPLE_TEXT,
    );
    title.content.h_scale = 0.8;
    objects.push(GraphicObject::Text(title));

    let mut bold = text_object(
        101,
        StBox::new(15.0, 45.0, 180.0, 16.0),
        2,
        14.0,
        "Bold / italic / bold italic text",
    );
    bold.content.weight = 700;
    objects.push(GraphicObject::Text(bold));

    let mut italic = text_object(
        102,
        StBox::new(15.0, 66.0, 180.0, 16.0),
        3,
        14.0,
        "Italic text with italic font resource",
    );
    italic.content.italic = true;
    italic.content.fill_color = Some(solid_rgb(20, 80, 180, 255));
    objects.push(GraphicObject::Text(italic));

    let mut rotated = text_object(
        103,
        StBox::new(15.0, 90.0, 180.0, 16.0),
        4,
        12.0,
        "ReadDirection=90",
    );
    rotated.content.read_direction = 90;
    rotated.content.char_direction = 90;
    objects.push(GraphicObject::Text(rotated));

    let mut ctm_text = text_object(
        104,
        StBox::new(15.0, 120.0, 100.0, 16.0),
        1,
        12.0,
        "CTM rotation",
    );
    ctm_text.content.graphic.ctm = Some(StArray::new(vec![0.866, 0.5, -0.5, 0.866, 0.0, 0.0]));
    objects.push(GraphicObject::Text(ctm_text));

    let mut merged = text_object(105, StBox::new(15.0, 150.0, 180.0, 18.0), 1, 14.0, "AB");
    merged.content.cg_transforms = vec![CgTransform {
        code_position: 0,
        code_count: 2,
        glyph_count: 1,
        glyphs: Some("1".to_owned()),
    }];
    objects.push(GraphicObject::Text(merged));

    let mut split = text_object(106, StBox::new(15.0, 175.0, 180.0, 18.0), 1, 14.0, "X");
    split.content.cg_transforms = vec![CgTransform {
        code_position: 0,
        code_count: 1,
        glyph_count: 2,
        glyphs: Some("2,3".to_owned()),
    }];
    objects.push(GraphicObject::Text(split));

    let mut multi = text_object(
        107,
        StBox::new(15.0, 200.0, 180.0, 24.0),
        1,
        11.0,
        "first segment",
    );
    multi.content.text_codes = vec![
        text_code("first segment", 0.0, 12.0),
        text_code("second segment", 0.0, 24.0),
    ];
    multi.content.text_codes[1].delta_x = Some(DeltaArray::new(vec![8.0; 14]));
    multi.content.text_codes[1].delta_y = Some(DeltaArray::new(vec![0.0; 14]));
    multi.content.fill_color = Some(solid_rgb(180, 40, 40, 255));
    multi.content.stroke_color = Some(solid_rgb(0, 0, 0, 255));
    multi.content.stroke = true;
    objects.push(GraphicObject::Text(multi));

    for (id, y, read_direction, char_direction) in [
        (108, 230.0, 180, 0),
        (109, 250.0, 270, 90),
        (110, 270.0, 0, 90),
    ] {
        let mut direction = text_object(
            id,
            StBox::new(15.0, y, 180.0, 16.0),
            4,
            11.0,
            &format!("ReadDirection={read_direction} CharDirection={char_direction}"),
        );
        direction.content.read_direction = read_direction;
        direction.content.char_direction = char_direction;
        direction.content.weight = 700;
        direction.content.italic = true;
        objects.push(GraphicObject::Text(direction));
    }

    sample.set_layers(vec![Layer {
        id: StId::new(10),
        layer_type: LayerType::Body,
        draw_param: None,
        objects,
    }])?;
    sample.save(path)?;

    Ok(SampleStats {
        objects: 11,
        features: "fonts, weight/italic, HScale, ReadDirection/CharDirection, CTM, CGTransform merge/split, multi TextCode, stroke/fill",
    })
}

fn font(id: u32, name: &str, bold: bool, italic: bool) -> Font {
    Font {
        id: StId::new(id),
        font_name: name.to_owned(),
        family_name: Some(name.to_owned()),
        charset: Charset::Unicode,
        italic,
        bold,
        serif: false,
        fixed_width: false,
        font_file: None,
    }
}

fn build_graphics_sample(path: &Path) -> Result<SampleStats, Box<dyn Error>> {
    let mut sample = Sample::create("sample-graphics", SAMPLE_GRAPHICS)?;
    sample.write_image()?;

    let mut objects = Vec::new();

    let mut solid = path_object(
        200,
        StBox::new(15.0, 20.0, 80.0, 45.0),
        &rect_data(80.0, 45.0),
        Some(solid_rgb(0, 0, 0, 255)),
        Some(solid_rgb(220, 235, 245, 255)),
    );
    solid.content.graphic.line_width = 2.0;
    objects.push(GraphicObject::Path(solid));

    let mut dashed = path_object(
        201,
        StBox::new(115.0, 20.0, 80.0, 45.0),
        "M 0 0 L 80 0 L 80 45 L 0 45 Z",
        Some(solid_rgb(180, 40, 40, 255)),
        None,
    );
    dashed.content.graphic.cap = Cap::Round;
    dashed.content.graphic.join = Join::Round;
    dashed.content.graphic.dash_offset = 2.0;
    dashed.content.graphic.dash_pattern = Some(StArray::new(vec![4.0, 2.0]));
    objects.push(GraphicObject::Path(dashed));

    let mut curve = path_object(
        202,
        StBox::new(15.0, 80.0, 180.0, 50.0),
        "M 0 0 C 30 50 60 -20 90 20 C 120 60 150 10 180 30",
        Some(solid_rgb(30, 120, 90, 255)),
        Some(solid_rgb(200, 245, 225, 160)),
    );
    curve.content.graphic.line_width = 3.0;
    curve.content.rule = PathRule::EvenOdd;
    objects.push(GraphicObject::Path(curve));

    objects.push(GraphicObject::Image(image_object(
        203,
        StBox::new(15.0, 145.0, 60.0, 60.0),
        30,
    )));

    let composite = CompositeObject {
        id: StId::new(204),
        content: CompositeContent {
            graphic: graphic_unit(StBox::new(90.0, 145.0, 50.0, 50.0)),
            resource_id: StRefId::new(40),
        },
    };
    objects.push(GraphicObject::Composite(composite));

    let block = PageBlockObject {
        id: StId::new(205),
        block: PageBlock {
            objects: vec![GraphicObject::Path(path_object(
                206,
                StBox::new(150.0, 145.0, 45.0, 45.0),
                &rect_data(45.0, 45.0),
                Some(solid_rgb(80, 80, 80, 255)),
                Some(solid_rgb(255, 220, 120, 255)),
            ))],
        },
    };
    objects.push(GraphicObject::PageBlock(block));

    let draw_param = DrawParam {
        id: StId::new(20),
        relative: None,
        fill_color: Some(solid_rgb(90, 170, 230, 180)),
        stroke_color: Some(solid_rgb(20, 40, 80, 255)),
        line_width: 1.5,
        join: "Round".to_owned(),
        cap: "Round".to_owned(),
        dash_offset: 0.0,
        dash_pattern: Some(StArray::new(vec![3.0, 1.0])),
        miter_limit: 4.234,
    };

    let resource = Res {
        base_loc: StLoc::new("."),
        resources: vec![
            Resource::Fonts(Fonts {
                fonts: vec![font(1, "SimSun", false, false)],
            }),
            Resource::DrawParams(DrawParams {
                draw_params: vec![draw_param],
            }),
            Resource::MultiMedias(MultiMedias {
                multi_medias: vec![MultiMedia {
                    id: StId::new(30),
                    media_type: MultiMediaType::Image,
                    format: Some("PNG".to_owned()),
                    media_file: StLoc::new("Res/Image_1.png"),
                }],
            }),
            Resource::CompositeGraphicUnits(CompositeGraphicUnits {
                units: vec![CompositeGraphicUnit {
                    id: StId::new(40),
                    thumbnail: None,
                    substitution: None,
                    content: PageBlock {
                        objects: vec![GraphicObject::Path(path_object(
                            207,
                            StBox::new(0.0, 0.0, 50.0, 50.0),
                            &rect_data(50.0, 50.0),
                            Some(solid_rgb(255, 255, 255, 255)),
                            Some(solid_rgb(70, 130, 180, 255)),
                        ))],
                    },
                    width: 50.0,
                    height: 50.0,
                }],
            }),
        ],
    };
    sample.write_resource(resource)?;

    let mut outlined = path_object(
        208,
        StBox::new(15.0, 220.0, 180.0, 45.0),
        &rect_data(180.0, 45.0),
        Some(solid_rgb(120, 70, 160, 255)),
        Some(solid_rgb(240, 235, 255, 255)),
    );
    outlined.content.graphic.draw_param = Some(StRefId::new(20));
    objects.push(GraphicObject::Path(outlined));

    sample.set_layers(vec![Layer {
        id: StId::new(11),
        layer_type: LayerType::Body,
        draw_param: None,
        objects,
    }])?;
    sample.save(path)?;

    Ok(SampleStats {
        objects: 7,
        features: "filled/stroked paths, caps/joins/dash, CTM-free paths, PNG image with border, composite resource, nested page block, draw param",
    })
}

fn build_color_sample(path: &Path) -> Result<SampleStats, Box<dyn Error>> {
    let mut sample = Sample::create("sample-color", SAMPLE_COLOR)?;

    let color_spaces = ColorSpaces {
        color_spaces: vec![
            ColorSpace {
                id: StId::new(10),
                color_space_type: ColorSpaceType::Gray,
                bits_per_component: 8,
                profile: None,
                palette: None,
            },
            ColorSpace {
                id: StId::new(11),
                color_space_type: ColorSpaceType::Rgb,
                bits_per_component: 8,
                profile: None,
                palette: Some(Palette {
                    values: vec![
                        StArray::new(vec![255.0, 0.0, 0.0]),
                        StArray::new(vec![0.0, 160.0, 0.0]),
                        StArray::new(vec![0.0, 0.0, 255.0]),
                    ],
                }),
            },
            ColorSpace {
                id: StId::new(12),
                color_space_type: ColorSpaceType::Cmyk,
                bits_per_component: 8,
                profile: None,
                palette: None,
            },
        ],
    };
    sample.write_resource(Res {
        base_loc: StLoc::new("."),
        resources: vec![
            Resource::ColorSpaces(color_spaces),
            Resource::Fonts(Fonts {
                fonts: vec![font(1, "SimSun", false, false)],
            }),
        ],
    })?;

    let mut objects = Vec::new();

    let mut gray = path_object(
        300,
        StBox::new(15.0, 20.0, 50.0, 40.0),
        &rect_data(50.0, 40.0),
        None,
        Some(space_color(10, vec![128], None, 255)),
    );
    gray.content.fill = true;
    objects.push(GraphicObject::Path(gray));

    let mut rgb = path_object(
        301,
        StBox::new(75.0, 20.0, 50.0, 40.0),
        &rect_data(50.0, 40.0),
        None,
        Some(space_color(11, vec![255, 40, 40], None, 255)),
    );
    rgb.content.fill = true;
    objects.push(GraphicObject::Path(rgb));

    let mut cmyk = path_object(
        302,
        StBox::new(135.0, 20.0, 50.0, 40.0),
        &rect_data(50.0, 40.0),
        None,
        Some(space_color(12, vec![0, 220, 220, 0], None, 255)),
    );
    cmyk.content.fill = true;
    objects.push(GraphicObject::Path(cmyk));

    let mut indexed = path_object(
        303,
        StBox::new(15.0, 70.0, 50.0, 40.0),
        &rect_data(50.0, 40.0),
        None,
        Some(space_color(11, vec![], Some(2), 180)),
    );
    indexed.content.fill = true;
    objects.push(GraphicObject::Path(indexed));

    let mut alpha = path_object(
        304,
        StBox::new(75.0, 70.0, 50.0, 40.0),
        &rect_data(50.0, 40.0),
        None,
        Some(solid_rgb(255, 180, 0, 96)),
    );
    alpha.content.fill = true;
    objects.push(GraphicObject::Path(alpha));

    let mut axial = path_object(
        305,
        StBox::new(15.0, 125.0, 180.0, 35.0),
        &rect_data(180.0, 35.0),
        None,
        Some(gradient_color(ColorKind::AxialShd(axial_gradient(
            StPos { x: 0.0, y: 0.0 },
            StPos { x: 180.0, y: 0.0 },
            vec![
                solid_rgb(255, 0, 0, 255),
                solid_rgb(0, 180, 0, 255),
                solid_rgb(0, 0, 255, 255),
            ],
        )))),
    );
    axial.content.fill = true;
    objects.push(GraphicObject::Path(axial));

    let mut axial_repeat = path_object(
        311,
        StBox::new(15.0, 285.0, 180.0, 8.0),
        &rect_data(180.0, 8.0),
        None,
        Some(gradient_color(ColorKind::AxialShd({
            let mut shd = axial_gradient(
                StPos { x: 0.0, y: 0.0 },
                StPos { x: 60.0, y: 0.0 },
                vec![solid_rgb(255, 240, 120, 255), solid_rgb(40, 90, 200, 255)],
            );
            shd.map_type = MapType::Repeat;
            shd.map_unit = Some(60.0);
            shd.extend = 2;
            shd
        }))),
    );
    axial_repeat.content.fill = true;
    objects.push(GraphicObject::Path(axial_repeat));

    let mut radial = path_object(
        306,
        StBox::new(15.0, 170.0, 80.0, 55.0),
        &rect_data(80.0, 55.0),
        None,
        Some(gradient_color(ColorKind::RadialShd(radial_gradient(
            StPos { x: 40.0, y: 28.0 },
            vec![solid_rgb(255, 255, 240, 255), solid_rgb(40, 80, 180, 255)],
        )))),
    );
    radial.content.fill = true;
    objects.push(GraphicObject::Path(radial));

    let mut radial_reflect = path_object(
        312,
        StBox::new(105.0, 125.0, 90.0, 30.0),
        &rect_data(90.0, 30.0),
        None,
        Some(gradient_color(ColorKind::RadialShd({
            let mut shd = radial_gradient(
                StPos { x: 45.0, y: 15.0 },
                vec![solid_rgb(250, 250, 250, 255), solid_rgb(160, 50, 180, 255)],
            );
            shd.map_type = MapType::Reflect;
            shd.eccentricity = 0.4;
            shd.angle = 30.0;
            shd.extend = 3;
            shd
        }))),
    );
    radial_reflect.content.fill = true;
    objects.push(GraphicObject::Path(radial_reflect));

    let mut gouraud = path_object(
        307,
        StBox::new(105.0, 170.0, 90.0, 55.0),
        &rect_data(90.0, 55.0),
        None,
        Some(gradient_color(ColorKind::GouraudShd(gouraud_gradient(
            vec![
                gouraud_point(0.0, 0.0, solid_rgb(255, 0, 0, 255)),
                gouraud_point(90.0, 0.0, solid_rgb(0, 255, 0, 255)),
                gouraud_point(0.0, 55.0, solid_rgb(0, 0, 255, 255)),
            ],
        )))),
    );
    gouraud.content.fill = true;
    objects.push(GraphicObject::Path(gouraud));

    let mut la_gouraud = path_object(
        308,
        StBox::new(15.0, 235.0, 80.0, 40.0),
        &rect_data(80.0, 40.0),
        None,
        Some(gradient_color(ColorKind::LaGouraudShd(
            la_gouraud_gradient(vec![
                la_gouraud_point(0.0, 0.0, solid_rgb(255, 255, 0, 255)),
                la_gouraud_point(80.0, 0.0, solid_rgb(255, 0, 255, 255)),
                la_gouraud_point(0.0, 40.0, solid_rgb(0, 255, 255, 255)),
                la_gouraud_point(80.0, 40.0, solid_rgb(0, 0, 0, 255)),
            ]),
        ))),
    );
    la_gouraud.content.fill = true;
    objects.push(GraphicObject::Path(la_gouraud));

    let pattern_color = Color {
        kind: ColorKind::Pattern(Pattern {
            cell_content: CellContent {
                thumbnail: None,
                objects: vec![GraphicObject::Path(path_object(
                    309,
                    StBox::new(0.0, 0.0, 10.0, 10.0),
                    &rect_data(10.0, 10.0),
                    Some(solid_rgb(200, 40, 40, 255)),
                    Some(solid_rgb(255, 230, 160, 255)),
                ))],
            },
            width: 10.0,
            height: 10.0,
            x_step: Some(10.0),
            y_step: Some(10.0),
            reflect_method: PatternReflect::Normal,
            relative_to: PatternRelativeTo::Object,
            ctm: None,
        }),
        ..Default::default()
    };
    let mut pattern = path_object(
        310,
        StBox::new(105.0, 235.0, 90.0, 40.0),
        &rect_data(90.0, 40.0),
        None,
        Some(pattern_color),
    );
    pattern.content.fill = true;
    objects.push(GraphicObject::Path(pattern));

    sample.set_layers(vec![Layer {
        id: StId::new(12),
        layer_type: LayerType::Body,
        draw_param: None,
        objects,
    }])?;
    sample.save(path)?;

    Ok(SampleStats {
        objects: 12,
        features: "GRAY/RGB/CMYK color spaces, palette index, alpha, axial/radial/Gouraud/LaGouraud gradients, pattern",
    })
}

fn build_clip_sample(path: &Path) -> Result<SampleStats, Box<dyn Error>> {
    let mut sample = Sample::create("sample-clip", SAMPLE_CLIP)?;
    sample.write_resource(Res {
        base_loc: StLoc::new("."),
        resources: vec![Resource::Fonts(Fonts {
            fonts: vec![font(1, "SimSun", false, false)],
        })],
    })?;

    let mut objects = Vec::new();

    let mut simple = path_object(
        400,
        StBox::new(15.0, 20.0, 180.0, 60.0),
        &rect_data(180.0, 60.0),
        Some(solid_rgb(40, 80, 160, 255)),
        Some(solid_rgb(220, 235, 255, 255)),
    );
    simple.content.graphic.clips = Some(clip_from_path(
        StBox::new(15.0, 20.0, 90.0, 60.0),
        &rect_data(90.0, 60.0),
    ));
    objects.push(GraphicObject::Path(simple));

    let mut complex = path_object(
        401,
        StBox::new(15.0, 95.0, 180.0, 70.0),
        &rect_data(180.0, 70.0),
        Some(solid_rgb(150, 60, 40, 255)),
        Some(solid_rgb(255, 235, 220, 255)),
    );
    let complex_clip = "M 0 0 L 60 0 L 70 35 L 45 70 L 20 55 L 0 70 Z \
                        M 80 10 C 110 -10 140 40 170 15 L 180 60 L 80 60 Z";
    complex.content.graphic.clips = Some(Clips {
        clips: vec![Clip {
            areas: vec![ClipArea {
                draw_param: None,
                ctm: Some(StArray::new(vec![1.0, 0.0, 0.0, 1.0, 10.0, 5.0])),
                content: ClipContent::Path(ClipPath {
                    content: clip_path_content(StBox::new(15.0, 95.0, 180.0, 70.0), complex_clip),
                }),
            }],
        }],
    });
    objects.push(GraphicObject::Path(complex));

    let mut text_clipped = text_object(
        402,
        StBox::new(15.0, 180.0, 180.0, 30.0),
        1,
        24.0,
        "CLIPPED TEXT",
    );
    text_clipped.content.fill_color = Some(solid_rgb(20, 100, 180, 255));
    text_clipped.content.graphic.clips = Some(text_clip(TextContent {
        graphic: graphic_unit(StBox::new(15.0, 180.0, 90.0, 30.0)),
        font: StRefId::new(1),
        size: 24.0,
        fill: true,
        text_codes: vec![text_code("CLIPPED TEXT", 0.0, 24.0)],
        ..Default::default()
    }));
    objects.push(GraphicObject::Text(text_clipped));

    let mut multi_area = path_object(
        403,
        StBox::new(15.0, 225.0, 180.0, 55.0),
        &rect_data(180.0, 55.0),
        Some(solid_rgb(90, 40, 140, 255)),
        Some(solid_rgb(240, 225, 255, 255)),
    );
    multi_area.content.graphic.clips = Some(Clips {
        clips: vec![Clip {
            areas: vec![
                ClipArea {
                    draw_param: None,
                    ctm: None,
                    content: ClipContent::Path(ClipPath {
                        content: clip_path_content(
                            StBox::new(15.0, 225.0, 70.0, 55.0),
                            &rect_data(70.0, 55.0),
                        ),
                    }),
                },
                ClipArea {
                    draw_param: None,
                    ctm: Some(StArray::new(vec![1.0, 0.0, 0.0, 1.0, 100.0, 0.0])),
                    content: ClipContent::Path(ClipPath {
                        content: clip_path_content(
                            StBox::new(15.0, 225.0, 60.0, 30.0),
                            "M 30 0 L 60 30 L 0 30 Z",
                        ),
                    }),
                },
            ],
        }],
    });
    objects.push(GraphicObject::Path(multi_area));

    let mut nested = path_object(
        404,
        StBox::new(15.0, 285.0, 180.0, 5.0),
        &rect_data(180.0, 5.0),
        None,
        Some(solid_rgb(120, 120, 120, 255)),
    );
    let mut inner_clip =
        clip_path_content(StBox::new(15.0, 285.0, 90.0, 5.0), &rect_data(90.0, 5.0));
    inner_clip.graphic.clips = Some(clip_from_path(
        StBox::new(15.0, 285.0, 45.0, 5.0),
        &rect_data(45.0, 5.0),
    ));
    nested.content.graphic.clips = Some(Clips {
        clips: vec![Clip {
            areas: vec![ClipArea {
                draw_param: None,
                ctm: None,
                content: ClipContent::Path(ClipPath {
                    content: inner_clip,
                }),
            }],
        }],
    });
    objects.push(GraphicObject::Path(nested));

    sample.set_layers(vec![Layer {
        id: StId::new(13),
        layer_type: LayerType::Body,
        draw_param: None,
        objects,
    }])?;
    sample.save(path)?;

    Ok(SampleStats {
        objects: 5,
        features: "path clip, complex multi-subpath clip, text clip, multiple areas with CTM, nested clip, no clip IDs",
    })
}
