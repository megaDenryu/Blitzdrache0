//! @explain @contract 起動引数を解析し、どのプロジェクトのどの世界を、どの材料でどこへベイクするかを読み取る。
//! 相対パスは、利用者の作業ディレクトリを基準に絶対パスへ変換する。この入口で相対パスを絶対パスへ変換するのは、この1か所だけである。

use blitz_chunk_editing_export::ソースルート;
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

pub(super) const 使い方: &str = "使い方: cargo xtask bake-project --project <プロジェクトフォルダー> --world <シーンのファイル(.blitzchunk)> --out <出力先フォルダー> [--assets <材料のソースルート>]
  プロジェクトのシーンのファイルと人物のフォルダーを、ゲームが読む実行時アセットへベイクする。
  出力先フォルダーの下に「実行時アセット」と「チャンクのソース」を作る。blitz_app の --asset-root には「実行時アセット」を渡す。
  相対パスは、コマンドを走らせた場所を基準にする。--assets を省くと、xtask がリポジトリの assets を渡す。
  終了コード: 0 はベイク成功、1 はベイク失敗、2 は引数の誤り。";

blitz_file::パスの木! {
    pub(super) ベイクの出力のパス {
        /// @coupled ゲームが `--asset-root` で読む実行時アセット。
        実行時アセット: ディレクトリ(実行時アセットのフォルダーのパス) = "実行時アセット" {},
        /// @explain アセットのコンパイラが読むチャンクのソース。世界の書き出しでここへ出力し、ベイクのときにここから読み込む中間データである。
        チャンクのソース: ディレクトリ(チャンクのソースのフォルダーのパス) = "チャンクのソース" {},
    }
}

/// @proof ベイクの指定とは、起動引数から読み取った、プロジェクトフォルダー・シーンのファイル・出力先フォルダー・材料のソースルートの組のことである。
pub(super) struct ベイクの指定 {
    pub(super) プロジェクト: 絶対ディレクトリパス,
    pub(super) シーンのファイル: 絶対ファイルパス,
    pub(super) 出力: ベイクの出力のパス,
    pub(super) 材料のソースルート: ソースルート,
}

pub(super) fn try_parse引数(引数list: &[String]) -> Result<ベイクの指定, String> {
    let (mut プロジェクト, mut シーン, mut 出力, mut 材料) = (None, None, None, None);
    let mut 残りの引数 = 引数list.iter();
    while let Some(引数名) = 残りの引数.next() {
        let 格納先 = match 引数名.as_str() {
            "--project" => &mut プロジェクト,
            "--world" => &mut シーン,
            "--out" => &mut 出力,
            "--assets" => &mut 材料,
            _ => return Err(format!("不明な引数: {引数名}")),
        };
        let 値 = 残りの引数.next().ok_or_else(|| format!("{引数名} の後に値が指定されていない"))?;
        if 格納先.replace(値.clone()).is_some() {
            return Err(format!("{引数名} が重複して指定されている"));
        }
    }
    let 必須の引数を取得する = |値: Option<String>, 引数名: &str| 値.ok_or_else(|| format!("{引数名} が指定されていない"));
    let try_to絶対ディレクトリパス = |値: String| 絶対ディレクトリパス::try_from起動引数(値).map_err(|エラー| エラー.to_string());
    Ok(ベイクの指定 {
        プロジェクト: try_to絶対ディレクトリパス(必須の引数を取得する(プロジェクト, "--project")?)?,
        シーンのファイル: 絶対ファイルパス::try_from起動引数(必須の引数を取得する(シーン, "--world")?).map_err(|エラー| エラー.to_string())?,
        出力: ベイクの出力のパス::ルートから組み立てる(try_to絶対ディレクトリパス(必須の引数を取得する(出力, "--out")?)?),
        材料のソースルート: ソースルート::ルートから組み立てる(try_to絶対ディレクトリパス(必須の引数を取得する(材料, "--assets")?)?),
    })
}
