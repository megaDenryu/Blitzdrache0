//! @explain @contract 契約する文言の型と、領域ごとの台帳の束ね。担当するのは「どの領域の台帳が検査の対象か」だけである。
//! 検査の手順は親モジュールが持ち、どの文言がどのファイルに在るべきかは各領域の台帳が持つ。

#[path = "table/xpbdソルバーの計測.rs"]
mod xpbdソルバーの計測;
#[path = "table/シェーダーの再読み込み.rs"]
mod シェーダーの再読み込み;
#[path = "table/大気の読み戻し.rs"]
mod 大気の読み戻し;
#[path = "table/布のxpbd参照.rs"]
mod 布のxpbd参照;
#[path = "table/影の距離区分の割り当て.rs"]
mod 影の距離区分の割り当て;
#[path = "table/空中透視の最遠距離.rs"]
mod 空中透視の最遠距離;
#[path = "table/終了時報告.rs"]
mod 終了時報告;

/// @explain @purpose 契約する文言1件。出す側と読む側が同じ文字列を持つことを、文言を台帳が1つ持つことで守る。
pub(super) struct 文言の契約 {
    pub(super) 文言: &'static str,
    pub(super) 現れるファイル一覧: &'static [&'static str], // 出す側と読む側の両方を並べる
}

/// @explain @contract 領域ごとの台帳。並びは検査の順にだけ効く。
pub(super) const 領域一覧: [&[文言の契約]; 7] = [
    &空中透視の最遠距離::文言一覧,
    &大気の読み戻し::文言一覧,
    &布のxpbd参照::文言一覧,
    &終了時報告::文言一覧,
    &シェーダーの再読み込み::文言一覧,
    &影の距離区分の割り当て::文言一覧,
    &xpbdソルバーの計測::文言一覧,
];
