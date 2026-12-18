use super::語list::語List;
use blitz_asset_compiler::ソースルート;

// @coupled 生成器の `生成の引数.rs` が同じ綴りを受け取る。
const ソースルートの選択肢の文字列: &str = "--source-root";

pub(super) fn ソース生成の引数を足す(並び: &mut 語List, ソースルート: Option<&ソースルート>) {
    if let Some(ルート) = ソースルート {
        並び.語を足す(ソースルートの選択肢の文字列);
        並び.パスを足す(ルート.プロセスの引数へ渡すディレクトリ());
    }
}
