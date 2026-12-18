//! @explain @contract @purpose @see 動物の区画(種類8)の内容の読み書き。世界に1つの区画であり、内容の先頭にチャンク座標を持たない。内容は、動物の件数(u32)・各動物のデータ列であり、どれもリトルエンディアンである。
//! 各動物は、識別子と動物定義の識別子(どちらも u16 のバイト数の後に UTF-8 のバイト列)・位置の x・y・z(f64、大域ワールド位置)・回転の x・y・z・w(f32、長さ1のクォータニオン)・大きさの x・y・z(f32)・画面に出す名前(u16 のバイト数の後に UTF-8 のバイト列)の順に並べる。
//! 動物定義の識別子が置ける動物の表に無い動物があれば、未知の動物定義として開くのを拒む。表を持たないエディターで開いたファイルを黙って壊さないためである。
//! 注意: 内容の読み進めは `チャンクの区画の読み進め` を使い、先頭のチャンク座標を読む `try_範囲を読む` は呼ばない。足りないときと余りがあるときの読めない理由を、ほかの区画と同じ1か所で作るためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「区画」「区画の内容」。

use blitz_design::MEntity;
use blitz_math::大域ワールド位置;

use super::チャンクの区画の読み進めdef::{チャンクの区画の読み進め, 件数の4バイト, 文字列のバイト列};
use super::世界のファイルのreadError;
use super::動物の区画のread_error::動物の区画のreadError;
use super::区画kind::区画Kind;
use crate::{三次元の回転, 世界の動物, 動物の確認Error, 動物の識別子, 動物の配置, 動物定義の識別子, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform};

// @explain 動物の区画の内容を読み、世界の動物にする。
pub(super) fn try_parse動物の区画の内容(内容: &[u8]) -> Result<世界の動物, 世界のファイルのreadError> {
    let mut 読み進め = チャンクの区画の読み進め::from内容と種類(内容, 区画Kind::動物);
    let 件数 = 読み進め.try_parse件数の4バイト()?;
    let 配置list = (0..件数).map(|動物の番号| try_parse動物1匹のバイト列(&mut 読み進め, 動物の番号)).collect::<Result<Vec<_>, _>>()?;
    読み進め.check読み終えたこと()?;
    世界の動物::try_from配置list(配置list).map_err(|理由| 読めない(動物の区画のreadError::値が不正(理由)))
}

// @explain 世界の動物を、動物の区画の内容のバイト列にする。
pub(super) fn 動物の区画の内容(動物: &世界の動物) -> Vec<u8> {
    let mut バイト列 = 件数の4バイト(動物.配置list().len()).to_vec();
    for 配置 in 動物.配置list() {
        バイト列.extend(文字列のバイト列(配置.識別子().表記()));
        バイト列.extend(文字列のバイト列(配置.定義の識別子().表記()));
        let transform = 配置.transform();
        for 成分 in [transform.位置().x(), transform.位置().y(), transform.位置().z()] {
            バイト列.extend(成分.値().to_le_bytes());
        }
        for 値 in transform.回転().to_xyzw配列().into_iter().chain(transform.大きさ().to倍率の配列()) {
            バイト列.extend(値.to_le_bytes());
        }
        バイト列.extend(文字列のバイト列(配置.画面に出す名前().表記()));
    }
    バイト列
}

fn try_parse動物1匹のバイト列(読み進め: &mut チャンクの区画の読み進め<'_>, 動物の番号: u32) -> Result<動物の配置, 世界のファイルのreadError> {
    let 文字列が不正 = || 読めない(動物の区画のreadError::識別子か名前が文字列でない { 動物の番号 });
    let 識別子 = 読み進め.try_parse文字列のバイト列()?.ok_or_else(文字列が不正)?;
    let 定義の表記 = 読み進め.try_parse文字列のバイト列()?.ok_or_else(文字列が不正)?;
    let 定義 = 動物定義の識別子::find表記(&定義の表記).ok_or(読めない(動物の区画のreadError::未知の動物定義 { 動物の番号 }))?;
    let 位置 = 大域ワールド位置::new(読み進め.try_parse大域メートルの8バイト()?, 読み進め.try_parse大域メートルの8バイト()?, 読み進め.try_parse大域メートルの8バイト()?);
    let 回転の成分 = [読み進め.try_parse単精度の4バイト()?, 読み進め.try_parse単精度の4バイト()?, 読み進め.try_parse単精度の4バイト()?, 読み進め.try_parse単精度の4バイト()?];
    let 倍率 = [読み進め.try_parse単精度の4バイト()?, 読み進め.try_parse単精度の4バイト()?, 読み進め.try_parse単精度の4バイト()?];
    let 名前 = 読み進め.try_parse文字列のバイト列()?.ok_or_else(文字列が不正)?;
    let 値が不正 = |理由: 動物の確認Error| 読めない(動物の区画のreadError::値が不正(理由));
    let 回転 = 三次元の回転::try_from_xyzw配列(回転の成分).map_err(|理由| 値が不正(理由.into()))?;
    let 大きさ = 軸ごとの大きさ::try_from倍率の配列(倍率).map_err(|理由| 値が不正(理由.into()))?;
    let 名前 = 画面に出す名前::try_new(名前).map_err(|理由| 値が不正(理由.into()))?;
    let 識別子 = 動物の識別子::try_new(識別子).map_err(値が不正)?;
    動物の配置::try_new(識別子, 定義, 配置情報のTransform::new(位置, 回転, 大きさ), 名前).map_err(値が不正)
}

fn 読めない(理由: 動物の区画のreadError) -> 世界のファイルのreadError {
    世界のファイルのreadError::動物の区画が不正(理由)
}
