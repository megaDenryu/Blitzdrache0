use sengen_egui::{スタイル, 色};

pub(super) const 開けない行: スタイル = スタイル {
    文字色: Some(色::from_gray(128)),
    ..スタイル::無指定
};
