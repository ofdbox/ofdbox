//! `Res.xsd`：字体、多媒体、颜色空间、绘制参数和复合图元资源。

use super::definition::{StArray, StId, StLoc, StRefId};
use super::page::{Color, PageBlock};

/// 资源文件根对象。
#[derive(Clone, Debug, PartialEq)]
pub struct Res {
    /// 资源基准路径。
    pub base_loc: StLoc,
    /// Ordered resource groups. The XML schema allows any order and repeated groups.
    pub resources: Vec<Resource>,
}

/// One resource group in a `Res` file.
#[derive(Clone, Debug, PartialEq)]
pub enum Resource {
    /// Color space resources.
    ColorSpaces(ColorSpaces),
    /// Draw parameter resources.
    DrawParams(DrawParams),
    /// Font resources.
    Fonts(Fonts),
    /// Multimedia resources.
    MultiMedias(MultiMedias),
    /// Composite graphic unit resources.
    CompositeGraphicUnits(CompositeGraphicUnits),
}

impl ofdbox_yaserde::YaSerialize for Resource {
    fn serialize<W: std::io::Write>(
        &self,
        writer: &mut ofdbox_yaserde::ser::Serializer<W>,
    ) -> ofdbox_yaserde::Result<()> {
        let name = match self {
            Self::ColorSpaces(_) => "ColorSpaces",
            Self::DrawParams(_) => "DrawParams",
            Self::Fonts(_) => "Fonts",
            Self::MultiMedias(_) => "MultiMedias",
            Self::CompositeGraphicUnits(_) => "CompositeGraphicUnits",
        };
        writer.set_start_event_name(Some(name.to_owned()));
        writer.set_skip_start_end(false);
        match self {
            Self::ColorSpaces(value) => value.serialize(writer),
            Self::DrawParams(value) => value.serialize(writer),
            Self::Fonts(value) => value.serialize(writer),
            Self::MultiMedias(value) => value.serialize(writer),
            Self::CompositeGraphicUnits(value) => value.serialize(writer),
        }
    }

    fn serialize_attributes(
        &self,
        attributes: Vec<ofdbox_yaserde::__xml::attribute::OwnedAttribute>,
        namespace: ofdbox_yaserde::__xml::namespace::Namespace,
    ) -> ofdbox_yaserde::Result<(
        Vec<ofdbox_yaserde::__xml::attribute::OwnedAttribute>,
        ofdbox_yaserde::__xml::namespace::Namespace,
    )> {
        Ok((attributes, namespace))
    }
}

impl Res {
    /// All fonts across all `Fonts` groups.
    pub fn fonts(&self) -> impl Iterator<Item = &Font> {
        self.resources
            .iter()
            .filter_map(|resource| match resource {
                Resource::Fonts(fonts) => Some(fonts.fonts.iter()),
                _ => None,
            })
            .flatten()
    }

    /// All color spaces across all `ColorSpaces` groups.
    pub fn color_spaces(&self) -> impl Iterator<Item = &ColorSpace> {
        self.resources
            .iter()
            .filter_map(|resource| match resource {
                Resource::ColorSpaces(color_spaces) => Some(color_spaces.color_spaces.iter()),
                _ => None,
            })
            .flatten()
    }

    /// All draw parameters across all `DrawParams` groups.
    pub fn draw_params(&self) -> impl Iterator<Item = &DrawParam> {
        self.resources
            .iter()
            .filter_map(|resource| match resource {
                Resource::DrawParams(draw_params) => Some(draw_params.draw_params.iter()),
                _ => None,
            })
            .flatten()
    }

    /// All multimedia entries across all `MultiMedias` groups.
    pub fn multi_medias(&self) -> impl Iterator<Item = &MultiMedia> {
        self.resources
            .iter()
            .filter_map(|resource| match resource {
                Resource::MultiMedias(multi_medias) => Some(multi_medias.multi_medias.iter()),
                _ => None,
            })
            .flatten()
    }

    /// All composite graphic units across all groups.
    pub fn composite_graphic_units(&self) -> impl Iterator<Item = &CompositeGraphicUnit> {
        self.resources
            .iter()
            .filter_map(|resource| match resource {
                Resource::CompositeGraphicUnits(units) => Some(units.units.iter()),
                _ => None,
            })
            .flatten()
    }

    /// Append a multimedia entry to the first `MultiMedias` group, creating one if needed.
    pub fn push_multi_media(&mut self, media: MultiMedia) {
        for resource in &mut self.resources {
            if let Resource::MultiMedias(multi_medias) = resource {
                multi_medias.multi_medias.push(media);
                return;
            }
        }
        self.resources.push(Resource::MultiMedias(MultiMedias {
            multi_medias: vec![media],
        }));
    }
}

impl ofdbox_yaserde::YaSerialize for Res {
    fn serialize<W: std::io::Write>(
        &self,
        writer: &mut ofdbox_yaserde::ser::Serializer<W>,
    ) -> ofdbox_yaserde::Result<()> {
        let namespace = crate::model_xml::OFD_NAMESPACE;
        let previous_namespace = writer
            .current_namespace()
            .map(std::string::ToString::to_string);
        writer.push_namespaces(vec![("ofd".to_string(), namespace.to_string())]);
        writer.set_current_namespace(Some(namespace.to_string()));
        let element_name = writer.element_name(Some(namespace), "Res", None);
        writer
            .write(
                ofdbox_yaserde::__xml::writer::XmlEvent::start_element(element_name.as_str())
                    .ns("ofd", namespace)
                    .attr("BaseLoc", self.base_loc.as_str()),
            )
            .map_err(ofdbox_yaserde::Error::custom)?;
        for resource in &self.resources {
            resource.serialize(writer)?;
        }
        writer
            .write(ofdbox_yaserde::__xml::writer::XmlEvent::end_element())
            .map_err(ofdbox_yaserde::Error::custom)?;
        writer.pop_namespaces();
        writer.set_current_namespace(previous_namespace);
        Ok(())
    }

    fn serialize_attributes(
        &self,
        attributes: Vec<ofdbox_yaserde::__xml::attribute::OwnedAttribute>,
        namespace: ofdbox_yaserde::__xml::namespace::Namespace,
    ) -> ofdbox_yaserde::Result<(
        Vec<ofdbox_yaserde::__xml::attribute::OwnedAttribute>,
        ofdbox_yaserde::__xml::namespace::Namespace,
    )> {
        Ok((attributes, namespace))
    }
}

impl ofdbox_yaserde::YaDeserialize for Res {
    fn deserialize<R: std::io::Read>(
        reader: &mut ofdbox_yaserde::de::Deserializer<R>,
    ) -> ofdbox_yaserde::Result<Self> {
        use ofdbox_yaserde::__xml::reader::XmlEvent;

        let event = reader.next_event()?;
        let XmlEvent::StartElement {
            name, attributes, ..
        } = event
        else {
            return Err(ofdbox_yaserde::Error::custom("Res 缺少起始元素"));
        };
        if name.local_name != "Res" {
            return Err(ofdbox_yaserde::Error::custom("Res 根元素名称错误"));
        }
        let base_loc = attributes
            .iter()
            .find(|attribute| attribute.name.local_name == "BaseLoc")
            .map(|attribute| StLoc::new(attribute.value.as_str()))
            .ok_or_else(|| ofdbox_yaserde::Error::custom("Res 缺少 BaseLoc"))?;

        let previous_namespace = reader
            .current_namespace()
            .map(std::string::ToString::to_string);
        let previous_aliases = reader.current_namespace_aliases().clone();
        reader.set_current_namespace(Some(crate::model_xml::OFD_NAMESPACE.to_string()));
        let mut aliases = previous_aliases.clone();
        aliases.insert(
            "http://www.ofdspec.org".to_owned(),
            crate::model_xml::OFD_NAMESPACE.to_owned(),
        );
        reader.set_namespace_aliases(aliases);

        let mut resources = Vec::new();
        loop {
            match reader.peek()?.to_owned() {
                XmlEvent::StartElement { name, .. } => {
                    let resource = match name.local_name.as_str() {
                        "ColorSpaces" => Resource::ColorSpaces(ColorSpaces::deserialize(reader)?),
                        "DrawParams" => Resource::DrawParams(DrawParams::deserialize(reader)?),
                        "Fonts" => Resource::Fonts(Fonts::deserialize(reader)?),
                        "MultiMedias" => Resource::MultiMedias(MultiMedias::deserialize(reader)?),
                        "CompositeGraphicUnits" => Resource::CompositeGraphicUnits(
                            CompositeGraphicUnits::deserialize(reader)?,
                        ),
                        other => {
                            return Err(ofdbox_yaserde::Error::custom(format!(
                                "未知的 Res 资源: {other}"
                            )));
                        }
                    };
                    resources.push(resource);
                    let _ = reader.next_event()?;
                }
                XmlEvent::EndElement { .. } | XmlEvent::EndDocument => break,
                _ => {
                    let _ = reader.next_event()?;
                }
            }
        }

        reader.set_current_namespace(previous_namespace);
        reader.set_namespace_aliases(previous_aliases);
        Ok(Self {
            base_loc,
            resources,
        })
    }
}

/// 颜色空间集合。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "ColorSpaces")]
pub struct ColorSpaces {
    /// 颜色空间。
    #[yaserde(rename = "ColorSpace")]
    pub color_spaces: Vec<ColorSpace>,
}

/// 颜色空间。
#[derive(Clone, Debug, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize)]
#[yaserde(rename = "ColorSpace")]
pub struct ColorSpace {
    /// 资源 ID。
    #[yaserde(attribute = true, rename = "ID")]
    pub id: StId,
    /// 颜色空间类型。
    #[yaserde(attribute = true, rename = "Type")]
    pub color_space_type: ColorSpaceType,
    /// 每分量位数。
    #[yaserde(
        attribute = true,
        rename = "BitsPerComponent",
        default = "default_bits"
    )]
    pub bits_per_component: i32,
    /// ICC 配置路径。
    #[yaserde(attribute = true, rename = "Profile")]
    pub profile: Option<StLoc>,
    /// 调色板。
    #[yaserde(rename = "Palette")]
    pub palette: Option<Palette>,
}

/// 颜色空间类型。
#[derive(Clone, Debug, Default, PartialEq, Eq, ofdbox_yaserde::DefaultYaSerde)]
pub enum ColorSpaceType {
    /// 灰度。
    Gray,
    /// RGB。
    #[default]
    Rgb,
    /// CMYK。
    Cmyk,
    /// 未知值。
    Other(String),
}

crate::impl_xml_enum_codec!(ColorSpaceType, Other, {
    Gray => "GRAY",
    Rgb => "RGB",
    Cmyk => "CMYK",
});

/// 调色板。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "Palette")]
pub struct Palette {
    /// 颜色值。
    #[yaserde(rename = "CV")]
    pub values: Vec<StArray>,
}

/// 绘制参数集合。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "DrawParams")]
pub struct DrawParams {
    /// 绘制参数。
    #[yaserde(rename = "DrawParam")]
    pub draw_params: Vec<DrawParam>,
}

/// 绘制参数。
#[derive(Clone, Debug, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize)]
#[yaserde(rename = "DrawParam")]
pub struct DrawParam {
    /// 资源 ID。
    #[yaserde(attribute = true, rename = "ID")]
    pub id: StId,
    /// 相对参数引用。
    #[yaserde(attribute = true, rename = "Relative")]
    pub relative: Option<StRefId>,
    /// 填充色。
    #[yaserde(rename = "FillColor")]
    pub fill_color: Option<Color>,
    /// 描边色。
    #[yaserde(rename = "StrokeColor")]
    pub stroke_color: Option<Color>,
    /// 线宽。
    #[yaserde(attribute = true, rename = "LineWidth", default = "default_line_width")]
    pub line_width: f64,
    /// 连接样式。
    #[yaserde(attribute = true, rename = "Join", default = "default_join")]
    pub join: String,
    /// 线端样式。
    #[yaserde(attribute = true, rename = "Cap", default = "default_cap")]
    pub cap: String,
    /// 虚线偏移。
    #[yaserde(attribute = true, rename = "DashOffset", default = "default_zero")]
    pub dash_offset: f64,
    /// 虚线模式。
    #[yaserde(attribute = true, rename = "DashPattern")]
    pub dash_pattern: Option<StArray>,
    /// 斜接限制。
    #[yaserde(attribute = true, rename = "MiterLimit", default = "default_miter")]
    pub miter_limit: f64,
}

/// 字体集合。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "Fonts")]
pub struct Fonts {
    /// 字体。
    #[yaserde(rename = "Font")]
    pub fonts: Vec<Font>,
}

/// 字体资源。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "Font")]
pub struct Font {
    /// 资源 ID。
    #[yaserde(attribute = true, rename = "ID")]
    pub id: StId,
    /// 字体名。
    #[yaserde(attribute = true, rename = "FontName")]
    pub font_name: String,
    /// 字体族名。
    #[yaserde(attribute = true, rename = "FamilyName")]
    pub family_name: Option<String>,
    /// 字符集。
    #[yaserde(attribute = true, rename = "Charset", default = "default_charset")]
    pub charset: Charset,
    /// 是否斜体。
    #[yaserde(attribute = true, rename = "Italic", default = "default_false")]
    pub italic: bool,
    /// 是否粗体。
    #[yaserde(attribute = true, rename = "Bold", default = "default_false")]
    pub bold: bool,
    /// 是否衬线。
    #[yaserde(attribute = true, rename = "Serif", default = "default_false")]
    pub serif: bool,
    /// 是否等宽。
    #[yaserde(attribute = true, rename = "FixedWidth", default = "default_false")]
    pub fixed_width: bool,
    /// 字体文件路径。
    #[yaserde(rename = "FontFile")]
    pub font_file: Option<StLoc>,
}

/// 字体字符集。
#[derive(Clone, Debug, Default, PartialEq, Eq, ofdbox_yaserde::DefaultYaSerde)]
pub enum Charset {
    /// 符号。
    Symbol,
    /// 简体中文。
    Prc,
    /// 繁体中文。
    Big5,
    /// Shift-JIS。
    ShiftJis,
    /// Wansung。
    Wansung,
    /// Johab。
    Johab,
    /// Unicode。
    #[default]
    Unicode,
    /// 未知值。
    Other(String),
}

crate::impl_xml_enum_codec!(Charset, Other, {
    Symbol => "symbol",
    Prc => "prc",
    Big5 => "big5",
    ShiftJis => "shift-jis",
    Wansung => "wansung",
    Johab => "johab",
    Unicode => "unicode",
});

/// 多媒体集合。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "MultiMedias")]
pub struct MultiMedias {
    /// 多媒体资源。
    #[yaserde(rename = "MultiMedia")]
    pub multi_medias: Vec<MultiMedia>,
}

/// 多媒体资源。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "MultiMedia")]
pub struct MultiMedia {
    /// 资源 ID。
    #[yaserde(attribute = true, rename = "ID")]
    pub id: StId,
    /// 资源类型。
    #[yaserde(attribute = true, rename = "Type")]
    pub media_type: MultiMediaType,
    /// 格式。
    #[yaserde(attribute = true, rename = "Format")]
    pub format: Option<String>,
    /// 媒体文件路径。
    #[yaserde(rename = "MediaFile")]
    pub media_file: StLoc,
}

/// 多媒体类型。
#[derive(Clone, Debug, Default, PartialEq, Eq, ofdbox_yaserde::DefaultYaSerde)]
pub enum MultiMediaType {
    /// 图像。
    #[default]
    Image,
    /// 音频。
    Audio,
    /// 视频。
    Video,
    /// 未知值。
    Other(String),
}

crate::impl_xml_enum_codec!(MultiMediaType, Other, {
    Image => "Image",
    Audio => "Audio",
    Video => "Video",
});

/// 复合图元集合。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "CompositeGraphicUnits")]
pub struct CompositeGraphicUnits {
    /// 复合图元。
    #[yaserde(rename = "CompositeGraphicUnit")]
    pub units: Vec<CompositeGraphicUnit>,
}

/// 复合图元。
#[derive(
    Clone, Debug, Default, PartialEq, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize,
)]
#[yaserde(rename = "CompositeGraphicUnit")]
pub struct CompositeGraphicUnit {
    /// 资源 ID。
    #[yaserde(attribute = true, rename = "ID")]
    pub id: StId,
    /// 缩略图引用。
    #[yaserde(rename = "Thumbnail")]
    pub thumbnail: Option<StRefId>,
    /// 替换资源引用。
    #[yaserde(rename = "Substitution")]
    pub substitution: Option<StRefId>,
    /// 图元内容。
    #[yaserde(rename = "Content")]
    pub content: PageBlock,
    /// 宽。
    #[yaserde(attribute = true, rename = "Width")]
    pub width: f64,
    /// 高。
    #[yaserde(attribute = true, rename = "Height")]
    pub height: f64,
}

fn default_charset() -> Charset {
    Charset::Unicode
}

fn default_false() -> bool {
    false
}

fn default_bits() -> i32 {
    8
}

fn default_line_width() -> f64 {
    0.353
}

fn default_join() -> String {
    "Miter".to_owned()
}

fn default_cap() -> String {
    "Butt".to_owned()
}

fn default_zero() -> f64 {
    0.0
}

fn default_miter() -> f64 {
    4.234
}

impl Default for Res {
    fn default() -> Self {
        Self {
            base_loc: StLoc::new("."),
            resources: Vec::new(),
        }
    }
}

impl Default for ColorSpace {
    fn default() -> Self {
        Self {
            id: StId::default(),
            color_space_type: ColorSpaceType::Rgb,
            bits_per_component: 8,
            profile: None,
            palette: None,
        }
    }
}

impl Default for DrawParam {
    fn default() -> Self {
        Self {
            id: StId::default(),
            relative: None,
            fill_color: None,
            stroke_color: None,
            line_width: 0.353,
            join: "Miter".to_owned(),
            cap: "Butt".to_owned(),
            dash_offset: 0.0,
            dash_pattern: None,
            miter_limit: 4.234,
        }
    }
}
