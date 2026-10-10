//! 引数一覧から起動要求を組み立てる工程。受け取るのは引数の並び、返すのは起動要求である。
//! 触れるのは組み立て中の起動設定だけであり、個別の引数の読み方は`setting_apply`とその先が持つ。
//!
//! 組み合わせの検査を走査の後ろへ置くのは、どの検査も「後から来る引数が無いこと」を条件に含むためである。
//! 指定の順序で結果が変わる検査は、利用者が並べ方を覚えていなければならない仕様になる。

use super::{local_visibility_settings, report_only_request, setting_apply, types, xpbd_solver_bench_request, 起動要求, 起動設定};
use crate::error::起動Error;
use crate::ゲームの既定の置き場の定義::ゲームの既定の置き場;

/// CLI引数から起動要求を解析する。粒子系の検証対象は`--particles`または`--surface-flow`で選ぶ。
/// `--shader-source`は監視・再コンパイル対象のエントリファイルを指す。`import`先の他ファイルは常にエントリと同じディレクトリから解決するため個別指定は不要。
pub(crate) fn try_引数を解析する(引数一覧: &[String]) -> Result<起動要求, 起動Error> {
    if let Some(指定) = xpbd_solver_bench_request::計測の要求を見分ける(引数一覧) {
        return Ok(起動要求::XPBD並列方式計測(指定?));
    }
    if let Some(要求) = report_only_request::報告だけの要求を見分ける(引数一覧) {
        return Ok(要求);
    }
    Ok(起動要求::描画実行(Box::new(try_起動設定を解析する(引数一覧)?)))
}

/// 引数を全部読み終えてから、組み合わせの成立を確かめる。走査の途中で確かめられないのは、どの検査も
/// 「後から来る引数が無いこと」を条件に含むためである。指定の順序で結果が変わる検査は、利用者が並べ方を
/// 覚えていなければならない仕様になる。
fn try_起動設定を解析する(引数一覧: &[String]) -> Result<起動設定, 起動Error> {
    let mut 起動設定 = 起動設定::try_既定値(引数一覧, &ゲームの既定の置き場::from実行ファイルの置き場())?;

    let mut 引数 = 引数一覧.iter();
    while let Some(引数値) = 引数.next() {
        setting_apply::try_apply引数値(&mut 起動設定, 引数値, &mut 引数)?;
    }
    types::check走査の書き出し先(起動設定.モード, &起動設定.フレームダンプ先)?;
    local_visibility_settings::check検収とフレームダンプの排他(起動設定.読み戻し検収.局所可視性の検収の形, &起動設定.フレームダンプ先)?;
    起動設定.ストリーミング.固定経路.try_into固定経路().map_err(|誤り| super::起動引数の解析Error::固定経路不正(誤り.to_string()))?;

    Ok(起動設定)
}
