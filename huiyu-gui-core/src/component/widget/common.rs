#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LayoutDirection {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimationType {
    None,
    FadeIn,
    FadeOut,
    ScaleIn,
    ScaleOut,
    SlideDown,
    SlideUp,
    Bounce,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageType {
    Info,
    Warning,
    Error,
    Success,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alignment {
    Start,
    Center,
    End,
    Stretch,
}

