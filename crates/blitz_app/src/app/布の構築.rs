//! 布素材の構築(判断52)。blitz_simの布データをGPU境界のバイト列へ変換する。
//! アタッチ先の選択は`attach`、目標拘束(上端行の固定と掴みの枠)の組み立ては`target_constraints`、素材の組み立ては`material`、
//! XPBDの参照比較の題材は`reference_preset`(題材の形が決める仕様と固定は`reference_shape`)にある。数値はFoxのスケール(1単位約1cm)前提。
//! 布の刻み幅は時間の規律の基本刻みをここで1度だけ検証付きの型にし、GPUの定数と参照計算の条件の両方へ同じ値を渡す。

#[path = "布の構築/attach.rs"]
mod attach;
#[path = "布の構築/material.rs"]
mod material;
#[path = "布の構築/preset.rs"]
mod preset;
#[path = "布の構築/参照比較の布.rs"]
mod 参照比較の布;
#[path = "布の構築/参照比較の題材の形.rs"]
mod 参照比較の題材の形;
#[path = "布の構築/布の目標拘束def.rs"]
mod 布の目標拘束def;
#[path = "布の構築/布の構築errordef.rs"]
mod 布の構築errordef;

use preset::{try_マントを構築する, try_吊るし布を構築する};
pub(crate) use 布の構築errordef::布の構築Error;

use super::布の参照比較def::布の参照比較;

/// 布モードから組み上げた布の一式。参照比較の方式だけが、終了時にCPUの参照計算と突き合わせる材料を持つ。
pub(super) struct 布の構築物 {
    pub(super) 素材: blitz_render::布素材,
    pub(super) プリセット: 布プリセット,
    pub(super) 参照比較: Option<布の参照比較>,
}

/// 起動指定の布モードから布の一式を作る。受け取るのはモードと描画シーン、
/// 返すのは布を持たない起動では`None`である。モードごとにどの原型へ布を張るかを決めるのはこの工程だけであり、
/// 呼び出し元はモードの種類を1つも知らずに一式を受け取る。
pub(super) fn try_布モードから構築する(布モード: crate::cli::布モード, 描画シーン: &blitz_render::描画シーン素材, 基本刻み: blitz_math::秒) -> Result<Option<布の構築物>, 布の構築Error> {
    let 刻み幅 = blitz_render::布の刻み幅::try_new(基本刻み)?;
    let (素材, プリセット, 参照比較) = match 布モード {
        crate::cli::布モード::なし => return Ok(None),
        crate::cli::布モード::吊るし布 => {
            let (素材, プリセット) = try_吊るし布を構築する(刻み幅)?;
            (素材, プリセット, None)
        }
        crate::cli::布モード::マント => {
            // マントはゲームがスキンと布を付ける描画対象(`scene_load::スキンと布を付ける描画対象の添字`が指す先頭)のスキン済み頂点を追う。
            let (素材, プリセット) = try_マントを構築する(描画シーン.先頭の描画対象().最詳細段の頂点一覧(), 刻み幅)?;
            (素材, プリセット, None)
        }
        crate::cli::布モード::XPBD参照比較 {
            コンプライアンス,
            床の下の固定点,
            曲げのコンプライアンス,
            題材の形,
        } => {
            let 指定 = 参照比較の布::参照比較の指定 {
                コンプライアンス,
                床の下の固定点,
                曲げのコンプライアンス,
                題材の形,
            };
            let (素材, プリセット, 参照比較) = 参照比較の布::try_参照比較の布を構築する(指定, 刻み幅)?;
            (素材, プリセット, Some(参照比較))
        }
    };
    Ok(Some(布の構築物 { 素材, プリセット, 参照比較 }))
}

pub(super) const 一辺粒子数: u32 = 32;
/// 掴み対象は布の下端行の左端(吊るし布・マントとも上端行は固定で掴めない)。
const 掴み粒子添字: u32 = (一辺粒子数 - 1) * 一辺粒子数;
const マント間隔: f32 = 3.2;
const 吊るし間隔: f32 = 0.05;
const 総質量: f32 = 4.0;

/// 掴み介入のカーソル→ワールド写像: 目標 = 中心 + 横基底*x_ndc + 縦基底*y_ndc(判断53の簡易写像)。
pub(super) struct 掴み写像 {
    pub(super) 中心: [f32; 3],
    pub(super) 横基底: [f32; 3],
    pub(super) 縦基底: [f32; 3],
}

/// 布シナリオごとの実行時パラメータ(判断56)。カプセルNoneはキャラ衝突なし。掴みの目標拘束添字は掴む介入が着脱する目標拘束の枠である。
pub(super) struct 布プリセット {
    pub(super) カプセル: Option<([f32; 3], [f32; 3], f32)>,
    pub(super) 掴み: 掴み写像,
    pub(super) 掴みの目標拘束添字: blitz_sim::拘束グラフ::目標拘束添字,
}

/// 前提: 帯数は上端行の粒子数(高々数百)でu16に収まる。
fn to帯数の実数(帯数: usize) -> f32 {
    f32::from(u16::try_from(帯数).unwrap_or_else(|_| panic!("帯数がu16に収まらない: {帯数}")))
}

fn to添字のusize(値: u32) -> usize {
    usize::try_from(値).unwrap_or_else(|_| panic!("頂点添字がusizeに収まらない: {値}"))
}
