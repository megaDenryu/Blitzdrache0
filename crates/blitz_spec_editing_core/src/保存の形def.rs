//! 仕様データの保存の形。リリースバージョン・開発バージョン・中身を持つJSONのオブジェクトで書く。
//! 番号の組を確認してから、中身を仕様シートの並びとして読む。

use blitz_editor_core::{保存の形のバージョン, 読み書きする保存の形のバージョン};
use serde_json::Value;

use crate::仕様シートdef::仕様シート;
use crate::仕様データ;
use crate::仕様データの読み込みerrordef::仕様データの読み込みError;

pub(crate) const 仕様データの点を除いた拡張子: &str = "blitzspec";

const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

// 保存の形は編集ファイルの型の外に閉じ、ファイルへの変換をここで行う。
pub(crate) fn to保存の形の値(ファイル: &仕様データ) -> Value {
    serde_json::json!({
        "リリースバージョン": 読み書きするバージョン.バージョン().リリースバージョン(),
        "開発バージョン": 読み書きするバージョン.バージョン().開発バージョン(),
        "中身": ファイル.シートlist(),
    })
}

pub(crate) fn try_from保存の形の値(mut 値: Value) -> Result<仕様データ, 仕様データの読み込みError> {
    let リリースバージョン = try_番号を読む(&値, "リリースバージョン")?;
    let 開発バージョン = try_番号を読む(&値, "開発バージョン")?;
    読み書きするバージョン.check読めるか(保存の形のバージョン::new(リリースバージョン, 開発バージョン))?;
    let 中身 = 値.get_mut("中身").map(Value::take).ok_or_else(|| 仕様データの読み込みError::形に合わない { 説明: "中身の欄が無い".to_string() })?;
    let シートlist = serde_json::from_value::<Vec<仕様シート>>(中身).map_err(|理由| 仕様データの読み込みError::形に合わない { 説明: 理由.to_string() })?;
    Ok(仕様データ::new(シートlist))
}

fn try_番号を読む(値: &Value, 欄の名前: &str) -> Result<u32, 仕様データの読み込みError> {
    値.get(欄の名前).and_then(Value::as_u64).and_then(|番号| u32::try_from(番号).ok()).ok_or_else(|| 仕様データの読み込みError::形に合わない {
        説明: format!("{欄の名前}の欄が無いか、u32の整数でない"),
    })
}
