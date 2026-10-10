//! ソース生成だけが使う、種・出力先・世界の広がりの引数列を組み立てる。

use blitz_asset_compiler::{ソースルート, マップ生成の乱数の種, 世界の広がり};

use super::spelling::{南北チャンク数の文字列, 東西チャンク数の文字列, 種の文字列};
use super::word_list::語List;
use crate::asset_generator::error::生成器の起動Error;

const 種の選択肢の文字列: &str = "--game-map-seed";
const ソースルートの選択肢の文字列: &str = "--source-root";
/// 次の2つの文字列は生成器側の解析境界`crates/blitz_asset_compiler/examples/generate_source_assets/generation_arguments.rs`にも置く。
const 東西チャンク数の選択肢の文字列: &str = "--world-east-chunks";
const 南北チャンク数の選択肢の文字列: &str = "--world-south-chunks";

pub(super) fn try_ソース生成の引数を足す(並び: &mut 語List, 種: Option<マップ生成の乱数の種>, ソースルート: Option<&ソースルート>, 広がり: Option<世界の広がり>) -> Result<(), 生成器の起動Error> {
    並び.try_値を足す(Some(種の選択肢の文字列), "場所巡りの世界の種", 種.map(種の文字列))?;
    if let Some(ルート) = ソースルート {
        並び.語を足す(ソースルートの選択肢の文字列);
        並び.パスを足す(ルート.プロセスの引数へ渡すディレクトリ());
    }
    並び.try_値を足す(Some(東西チャンク数の選択肢の文字列), "世界の東西チャンク数", 広がり.map(東西チャンク数の文字列))?;
    並び.try_値を足す(Some(南北チャンク数の選択肢の文字列), "世界の南北チャンク数", 広がり.map(南北チャンク数の文字列))
}
