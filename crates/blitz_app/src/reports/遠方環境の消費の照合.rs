//! @explain @purpose @coupled @external @see 遠方環境の消費の照合報告。注入した解析入力から板ごとの期待放射輝度を組み、その板が写った画素の実測と
//! 並べて1行ずつ出す。判定は`cargo xtask indirect-probe`がこの出力を読んで行う。
//!
//! 期待値の式をここで書き直さず`blitz_render`の消費式の正本へ委ねるのは、シェーダーがその正本のコピーだからである。
//! この報告が正本の本番外の呼び出し元であり、コピーが正本と一致していることを実機の絵で確認する唯一の経路である。
//!
//! ポスト処理を外した実行を前提にする。スワップチェーンの形式がsRGBであるため、その構成の書き込みは
//! 「線形の放射輝度を0から1へ切り詰めてsRGB符号化した値」そのものになり、期待値を閉じた式で作れる。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「3-Icの消費式と実装段割り」

#[path = "遠方環境の消費の照合/condition.rs"]
mod condition;
#[path = "遠方環境の消費の照合/injection_dispatch.rs"]
mod injection_dispatch;
#[path = "遠方環境の消費の照合/plates.rs"]
mod plates;
#[path = "遠方環境の消費の照合/projection.rs"]
mod projection;
#[path = "遠方環境の消費の照合/row.rs"]
mod row;
#[path = "遠方環境の消費の照合/報告error.rs"]
mod 報告error;
#[path = "遠方環境の消費の照合/期待の色.rs"]
mod 期待の色;
#[path = "遠方環境の消費の照合/鏡面の参照.rs"]
mod 鏡面の参照;

use blitz_engine::sky::太陽方向;
use blitz_math::大域ワールド位置;
use blitz_render::読み戻し画像;
use blitz_render::遠方環境::derived::鏡面畳込みの解像度;

pub(crate) use condition::遠方環境の検収条件;

use blitz_appearance::カメラ相対フレームの視点;

/// @explain 照合に要る材料。1フレームぶんの視点と読み戻し画像、それに注入した条件と太陽方向を束ねる。
pub(crate) struct 照合の材料<'a> {
    pub(crate) 条件: 遠方環境の検収条件,
    pub(crate) 画像: &'a 読み戻し画像,
    pub(crate) 視点情報: &'a カメラ相対フレームの視点,
    pub(crate) 大域ずらし量: 大域ワールド位置,
    pub(crate) 太陽方向: 太陽方向, // ワールドの向きを太陽相対座標へ変換するフレームがこの向きから決まる
}

pub(crate) fn 代表板を照合する(材料: &照合の材料<'_>) {
    let 解析入力 = 材料.条件.焼き上がりの解析入力();
    let 期待の材料 = 期待の色::期待の材料 {
        解析入力: &解析入力,
        鏡面の解像度: 鏡面畳込みの解像度::default(),
        太陽方向: 材料.太陽方向.単精度の成分をそのまま倍精度にした単位方向(),
    };
    for (番号, 板) in plates::板の宣言一覧().iter().enumerate() {
        match try_板1枚を照合する(材料, &期待の材料, 板, 番号) {
            Ok(()) => {}
            Err(理由) => println!("間接照明代表板 照合できなかった 番号={} 理由={理由}", 番号 + 1),
        }
    }
}

fn try_板1枚を照合する(材料: &照合の材料<'_>, 期待の材料: &期待の色::期待の材料<'_>, 板: &plates::板の宣言, 番号: usize) -> Result<(), 報告error::代表板の照合Error> {
    let 投影 = projection::try_板の中心を投影する(材料.視点情報, 板.中心, 材料.大域ずらし量, 材料.画像.幅(), 材料.画像.高さ())?;
    let 期待 = 期待の色::calc期待(期待の材料, 板, 投影.視線);
    let 実測 = 材料.画像.ピクセル(投影.横, 投影.縦).ok_or(報告error::代表板の照合Error::画素が画像の外にある { 横: 投影.横, 縦: 投影.縦 })?;
    row::print代表板の行(番号 + 1, &投影, &期待, [実測[0], 実測[1], 実測[2]]);
    Ok(())
}
