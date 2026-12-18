//! @explain @purpose @contract @see 骨格方式の規則が共有する材料。部品と接合点の文字列・骨格の面へ壁を食い込ませる量・はめ口1つの指定を組む工程・
//! 床を張る宣言を持つ。壁の外面へ何を差し込むかの宣言は`壁の飾りの選択肢`が持つ。
//!
//! 規則そのもの(`骨格を連ねる規則`)から分けるのは、文字列が複数のファイルへ写ると、Blender側が部品の名前を
//! 変えたときに1つだけ直し忘れる形の食い違いが起きるためである。
//!
//! **壁の位置も向きも書かない。** はめ口が面の位置と姿勢を宣言しており、壁がどの向きで立つかは接合が決める。
//!
//! 食い込ませる量0.02メートルは、部品の寸法から導出できない配置の決定である。零にすると骨格の柱と梁の外面(1.00)と
//! 壁の背面がちょうど同一平面になり、深度が競合する。**この破れは接触の検査に掛からず絵にだけ出る。**
//! 参照: `_doc/設計/部品カタログと接合点.md`「骨格と壁の対、扉の対」

use super::固定の骨格def::固定のはめ口;
use blitz_assembly::{壁の外面の飾り, 接合点名, 法線方向のずらし, 部品ID, 骨格へ張る床};
use blitz_math::メートル;

use super::壁の飾りの選択肢::{try_出窓を必ず差し込む, try_煙突を必ず立てる, try_飾りを付けない};

const 食い込ませる量: f32 = 0.02;

pub(super) const 骨格の文字列: &str = "Mod_Frame_Bay_Single";
pub(super) const 平壁の文字列: &str = "Mod_Wall_HalfTimber_Solid";
pub(super) const 窓壁の文字列: &str = "Mod_Wall_HalfTimber_Window";
pub(super) const 扉枠付きの壁の文字列: &str = "Mod_Wall_HalfTimber_DoorFrame";
pub(super) const 切妻屋根の文字列: &str = "Mod_Frame_Roof_Gable";
pub(super) const 床板の文字列: &str = "Mod_Frame_Floor";
pub(super) const 出窓の文字列: &str = "Mod_Tavern_Oriel_F2";
pub(super) const 煙突の文字列: &str = "Mod_Frame_Chimney_Segment";

/// @explain @contract 候補が1つだけのはめ口。その面には必ずその壁が入り、外面には何も付かない。
pub(super) fn try_必ず入れるはめ口(はめ口の文字列: &str, 部品の識別子: &str) -> Result<固定のはめ口, String> {
    try_壁をはめる(はめ口の文字列, 部品の識別子, try_飾りを付けない()?)
}

/// @contract @purpose 候補が1つだけのはめ口で、入った壁の外面へ必ず出窓が差し込まれる。
/// **候補を1つに固定するのは、絵に写ったものが突き合わせで確認した組み立てと同じであることを言えるようにするためである。**
pub(super) fn try_外面へ出窓を差し込むはめ口(はめ口の文字列: &str, 部品の識別子: &str) -> Result<固定のはめ口, String> {
    try_壁をはめる(はめ口の文字列, 部品の識別子, try_出窓を必ず差し込む()?)
}

/// @contract @explain 候補が1つだけのはめ口で、入った壁の外面へ必ず煙突が立つ。**煙突は葉でなく、1段目の上へさらに段が積まれる。**
pub(super) fn try_外面へ煙突を立てるはめ口(はめ口の文字列: &str, 部品の識別子: &str) -> Result<固定のはめ口, String> {
    try_壁をはめる(はめ口の文字列, 部品の識別子, try_煙突を必ず立てる()?)
}

/// @purpose @contract 骨格の床のはめ口へ床板を1枚張る宣言。**種で引かないのは、床の抜けが意匠の振れでなく破れに見えるためである。**
/// 食い込ませる量を持たないのは、床のはめ口と床の外枠が面の向かい合う隣接であり、重なる面をそもそも持たないためである。
pub(super) fn try_床を張る宣言() -> Result<骨格へ張る床, String> {
    Ok(骨格へ張る床::床を張る {
        部品: check部品識別子(床板の文字列)?,
        床のはめ口: check接合点名("床のはめ口")?,
        床の外枠: check接合点名("床の外枠")?,
    })
}

pub(super) fn check接合点名(文字列: &str) -> Result<接合点名, String> {
    接合点名::try_new(文字列).map_err(|エラー| エラー.to_string())
}

pub(super) fn check部品識別子(文字列: &str) -> Result<部品ID, String> {
    部品ID::try_new(文字列).map_err(|エラー| エラー.to_string())
}

fn try_壁をはめる(はめ口: &str, 部品: &str, 外面の飾り: 壁の外面の飾り) -> Result<固定のはめ口, String> {
    let ずらし = 法線方向のずらし::try_from食い込ませる量(メートル::new(食い込ませる量)).map_err(|理由| 理由.to_string())?;
    固定のはめ口::try_壁をはめる(check接合点名(はめ口)?, check部品識別子(部品)?, ずらし, 外面の飾り)
}
