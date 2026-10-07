//! 役割を持つパスを値とするCLI引数の解析。担当するのは`--shader-source`と`--asset-root`の2つであり、
//! どちらも読んだ文字列を、作業ディレクトリを基準に絶対パスへ直して役割の型へ包んで返す。
//!
//! 数や列挙を読む`value_args`と分けるのは、この2つだけが「同じ`PathBuf`の姿をした別物」を作る入口であり、
//! 包む先の型を取り違えても数の解析のように失敗しないためである。

use std::slice::Iter;

use super::{value_args, 起動引数エラー};
use crate::hot_reload::監視するシェーダーの入口ファイル;
use crate::runtime_assets::実行時アセットの置き場;

pub(super) fn シェーダー入口の指定の引数を処理する(引数: &mut Iter<String>) -> Result<監視するシェーダーの入口ファイル, 起動引数エラー> {
    let 値 = value_args::次の値を読む(引数, "--shader-source", 起動引数エラー::シェーダーソース不正)?;
    監視するシェーダーの入口ファイル::文字列から生成する(値).map_err(|理由| 起動引数エラー::シェーダーソース不正(理由.to_string()))
}

pub(super) fn アセットルートの指定の引数を処理する(引数: &mut Iter<String>) -> Result<実行時アセットの置き場, 起動引数エラー> {
    let 値 = value_args::次の値を読む(引数, "--asset-root", 起動引数エラー::アセットルート不正)?;
    実行時アセットの置き場::文字列から生成する(値).map_err(|理由| 起動引数エラー::アセットルート不正(理由.to_string()))
}
