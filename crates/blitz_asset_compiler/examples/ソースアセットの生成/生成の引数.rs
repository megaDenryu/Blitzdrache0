use blitz_asset_compiler::ソースルート;
use blitz_file::絶対ディレクトリパス;

const ソースルートの選択肢の文字列: &str = "--source-root";

pub(crate) fn try_引数一覧からソースルートを読む(引数一覧: &[String]) -> Result<ソースルート, String> {
    match 引数一覧 {
        [] => try_ソースルートを組み立てる(None),
        [選択肢, ルート] if 選択肢 == ソースルートの選択肢の文字列 => try_ソースルートを組み立てる(Some(ルート)),
        _ => Err(format!("{}は無指定か、ソースルートのパス1つを指定する", ソースルートの選択肢の文字列)),
    }
}

// @purpose 作業ディレクトリが変わっても同じ所に書くため、既定のルートはビルド時のマニフェストから求める。
fn try_ソースルートを組み立てる(引数: Option<&str>) -> Result<ソースルート, String> {
    if let Some(引数) = 引数 {
        return 絶対ディレクトリパス::try_from起動引数(引数).map(ソースルート::ルートから組み立てる).map_err(|エラー| エラー.to_string());
    }
    let マニフェストのディレクトリ = 絶対ディレクトリパス::try_fromビルド時に埋め込んだパス(env!("CARGO_MANIFEST_DIR")).map_err(|エラー| エラー.to_string())?;
    let リポジトリのルート = マニフェストのディレクトリ
        .親のディレクトリ()
        .and_then(|クレートフォルダー| クレートフォルダー.親のディレクトリ())
        .ok_or_else(|| format!("{マニフェストのディレクトリ} の2つ上にリポジトリのルートが無い"))?;
    Ok(ソースルート::リポジトリのルートから組み立てる(リポジトリのルート))
}
