//! @explain @contract @see eguiがテクスチャごとに持つ補間の指定(`TextureOptions`の拡大と縮小のフィルター)から、レンダラーのUIテクスチャの補間への変換。
//! 繰り返し(`wrap_mode`)と縮小段の補間(`mipmap_mode`)は変換しない。レンダラーのUIテクスチャは縮小段を持たず、縁の外を縁の色で埋める読み方だけを持つためである(判断33)。

pub(super) fn to_uiテクスチャの補間(指定: egui::TextureOptions) -> blitz_render::UIテクスチャの補間 {
    blitz_render::UIテクスチャの補間::new(to画素の補間(指定.magnification), to画素の補間(指定.minification))
}

fn to画素の補間(フィルター: egui::TextureFilter) -> blitz_render::画素の補間 {
    match フィルター {
        egui::TextureFilter::Nearest => blitz_render::画素の補間::最近傍,
        egui::TextureFilter::Linear => blitz_render::画素の補間::線形,
    }
}
