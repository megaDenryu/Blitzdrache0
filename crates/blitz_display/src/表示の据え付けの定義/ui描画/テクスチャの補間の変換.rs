//! eguiがテクスチャごとに持つ補間の指定(`TextureOptions`の拡大と縮小のフィルター)から、レンダラーのUIテクスチャの補間への写像。
//! 繰り返し(`wrap_mode`)と縮小段の補間(`mipmap_mode`)は写さない。レンダラーのUIテクスチャは縮小段を持たず、縁の外を縁の色で埋める読み方だけを持つためである(判断33)。

pub(super) fn eguiの補間の指定をuiテクスチャの補間へ変換する(指定: egui::TextureOptions) -> blitz_render::UIテクスチャの補間 {
    blitz_render::UIテクスチャの補間::生成する(フィルターを画素の補間へ変換する(指定.magnification), フィルターを画素の補間へ変換する(指定.minification))
}

fn フィルターを画素の補間へ変換する(フィルター: egui::TextureFilter) -> blitz_render::画素の補間 {
    match フィルター {
        egui::TextureFilter::Nearest => blitz_render::画素の補間::最近傍,
        egui::TextureFilter::Linear => blitz_render::画素の補間::線形,
    }
}
