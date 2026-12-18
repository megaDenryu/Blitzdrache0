//! @explain @purpose @external @see 頂点段のSPIR-Vへ、位置の組み込み出力を機材の最適化で揺らさない装飾(Invariant)を付ける工程。
//! 受け取るのは頂点段のSPIR-Vのバイト列、返すのは装飾を1つ足したバイト列である。
//!
//! この工程が要るのは、深度プリパスと色パスが同じ頂点段から同じ位置を出すことが、色パスの深度比較を等値にする条件そのものだからである
//! (参照: `_doc/設計/放射輝度問い合わせ階層.md`「IIaの実装設計」)。パイプラインが違えばドライバーが別の最適化を掛けうるため、
//! 同じソースであることは同じ値が出ることを保証しない。
//!
//! 注意: 生成器の側では付けられないことを実測で確認してある。slangc 2025.11は`[[vk::invariant]]`を未知の属性として警告し、
//! `precise`は装飾を1つも残さない。SPIR-VのInvariantは変数にしか付けられないため、Slangのspirv_asmから値へ付けるとspirv-valが
//! 「変数でなければならない」で落ちる。生成物の語の並びへ直に足すのが、この版のslangcで装飾を実在させる唯一の手立てである。
//! 装飾が実在することは`crates/blitz_display/src/テストツール/契約/頂点の位置の不変装飾.rs`が機械的に見る。

#[path = "位置の不変装飾/error.rs"]
mod error;
#[path = "位置の不変装飾/不変装飾の走査.rs"]
mod 不変装飾の走査;
#[path = "位置の不変装飾/語の列.rs"]
mod 語の列;

pub use error::位置の不変装飾Error;

/// @external SPIR-VのOpDecorateの命令コード。
pub(crate) const 命令コード_装飾指定: u16 = 71;
/// @external SPIR-Vの装飾BuiltInの値。
pub(crate) const 装飾種別_組み込み変数: u32 = 11;
/// @external SPIR-Vの装飾Invariantの値。
pub(crate) const 装飾種別_揺らし禁止: u32 = 18;
/// @external SPIR-Vの組み込みPositionの値。
pub(crate) const 組み込み変数種別_位置: u32 = 0;
/// @explain @external OpDecorateへ装飾1つを足すときの語数(命令の先頭語・対象id・装飾)。
const 装飾命令の語数: u32 = 3;

pub fn try_位置の不変装飾を付ける(spirv: &[u8]) -> Result<Vec<u8>, 位置の不変装飾Error> {
    let 語一覧 = 語の列::try_語へ分解する(spirv)?;
    let 命令一覧 = 語の列::命令一覧を列挙する(&語一覧);
    let 宣言 = 不変装飾の走査::find位置の宣言(&語一覧, &命令一覧).ok_or(位置の不変装飾Error::位置の組み込み出力が無い)?;
    if 不変装飾の走査::不変装飾が付いているか(&語一覧, &命令一覧, 宣言.変数id) {
        return Ok(語の列::バイト列へ戻す(&語一覧));
    }
    Ok(語の列::バイト列へ戻す(&装飾を挿し込む(&語一覧, 宣言)))
}

/// @explain @external @purpose 位置の組み込み出力の宣言の直後へ不変装飾を挿し込む。装飾の列の中へ入れるのは、SPIR-Vが装飾を型と変数の宣言より前の
/// 1つの区画へまとめることを要求するためである。
fn 装飾を挿し込む(語一覧: &[u32], 宣言: 不変装飾の走査::位置の宣言) -> Vec<u32> {
    let 命令の先頭語 = (装飾命令の語数 << 16) | u32::from(命令コード_装飾指定);
    let mut 結果 = Vec::with_capacity(語一覧.len() + 3);
    結果.extend_from_slice(&語一覧[..宣言.直後の語位置]);
    結果.extend_from_slice(&[命令の先頭語, 宣言.変数id, 装飾種別_揺らし禁止]);
    結果.extend_from_slice(&語一覧[宣言.直後の語位置..]);
    結果
}
