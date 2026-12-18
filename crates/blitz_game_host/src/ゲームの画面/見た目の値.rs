//! @explain @contract ゲームの画面の板の見た目の数(文字の大きさ・色・幅・余白)を1か所に置く。板の描き手は、数をここから読み、自分では決めない。

use egui::Color32;

pub(super) const 見出しの文字の大きさ: f32 = 44.0;
pub(super) const 案内の文字の大きさ: f32 = 20.0;
pub(super) const 進行の文字の大きさ: f32 = 22.0;
pub(super) const 台詞の話者の文字の大きさ: f32 = 18.0; // 文より小さくし、色も変えて、文と見分ける。
pub(super) const 台詞の文の文字の大きさ: f32 = 24.0; // 案内より大きくし、会話の板で最も読まれる文字にする。
pub(super) const 台詞の送りの文字の大きさ: f32 = 16.0; // 台詞の文より目立たないよう小さくする。
pub(super) const 文字の色: Color32 = Color32::from_rgb(245, 245, 240); // 地面も空も明るさが時刻によって変わるため、どちらの上でも読める白で固定し、後ろへ暗い背景を敷いて差を作る。
pub(super) const 台詞の話者の色: Color32 = Color32::from_rgb(255, 214, 128); // 板の背景の上で文の白と見分けられる暖かい色。色だけに頼らず大きさと位置でも分ける。
pub(super) const 台詞の送りの色: Color32 = Color32::from_rgb(190, 190, 184); // 文より目立たず、暗い板の上で読める明るさを保つ。
pub(super) const 板の背景の色: Color32 = Color32::from_black_alpha(170); // 地面の緑と空の水色のどちらの上でも文字がはっきり読めるだけの濃さにする。
pub(super) const 板の内側の余白: f32 = 28.0;
pub(super) const 板の角の丸み: f32 = 8.0;
pub(super) const 描画範囲の端からの距離: f32 = 24.0;
pub(super) const 見出しの後の空きの量: f32 = 16.0;
pub(super) const まとまりの間の空きの量: f32 = 12.0;
pub(super) const 台詞の送りの前の空きの量: f32 = 6.0;
pub(super) const 会話の板の幅の割合: f32 = 0.6; // 描く範囲の幅に対する、会話の板の外側の幅。
pub(super) const 会話の板の幅の下限: f32 = 480.0;
pub(super) const 会話の板の幅の上限: f32 = 960.0;
pub(super) const 台詞の文の最低行数: f32 = 3.0; // 3行までの文では、行を進めても板の高さが変わらない。
