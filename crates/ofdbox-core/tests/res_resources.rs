use ofdbox_core::model::res::{ColorSpaceType, Res, Resource};
use ofdbox_core::model_xml;

const RES_XML: &str = r#"<ofd:Res xmlns:ofd="http://www.ofdspec.org/2016" BaseLoc=".">
  <ofd:Fonts>
    <ofd:Font ID="1" FontName="First"/>
  </ofd:Fonts>
  <ofd:ColorSpaces>
    <ofd:ColorSpace ID="10" Type="RGB"/>
  </ofd:ColorSpaces>
  <ofd:Fonts>
    <ofd:Font ID="2" FontName="Second"/>
  </ofd:Fonts>
</ofd:Res>"#;

#[test]
fn preserves_repeated_resource_groups_in_order() {
    let res: Res = model_xml::from_str(RES_XML).expect("parse Res");
    assert_eq!(res.resources.len(), 3);
    assert!(matches!(res.resources[0], Resource::Fonts(_)));
    assert!(matches!(res.resources[1], Resource::ColorSpaces(_)));
    assert!(matches!(res.resources[2], Resource::Fonts(_)));
    assert_eq!(
        res.fonts()
            .map(|font| font.font_name.as_str())
            .collect::<Vec<_>>(),
        vec!["First", "Second"]
    );
    assert_eq!(
        res.color_spaces()
            .next()
            .map(|space| space.color_space_type.clone()),
        Some(ColorSpaceType::Rgb)
    );

    let written = model_xml::to_string(&res).expect("write Res");
    let first = written.find("First").expect("first font");
    let color = written.find("ColorSpace").expect("color space");
    let second = written.find("Second").expect("second font");
    assert!(first < color && color < second, "{written}");
}
