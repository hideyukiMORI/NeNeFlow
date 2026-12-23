use crate::ElementId;

#[derive(Debug)]
pub enum AnnotationEdit<'a> {
    Place {
        text: &'a str,
        x: f64,
        y: f64,
    },
    SetText {
        id: &'a ElementId,
        text: &'a str,
    },
    Resize {
        id: &'a ElementId,
        width: f64,
        height: f64,
    },
    Associate {
        source: &'a ElementId,
        target: &'a ElementId,
    },
}
