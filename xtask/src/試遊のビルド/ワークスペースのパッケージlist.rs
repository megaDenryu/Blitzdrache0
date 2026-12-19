//! @explain @contract ワークスペースのパッケージList: `cargo metadata` が答えた全部のパッケージを、`resolve` の解決した依存つきで持つ。名前か名前と版でパッケージを探す。

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::cargoのメタデータdef::Cargoのメタデータ;
use super::ワークスペースのパッケージdef::ワークスペースのパッケージ;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::解決したパッケージdef::解決したパッケージ;

pub(super) struct ワークスペースのパッケージList(Vec<ワークスペースのパッケージ>);

impl ワークスペースのパッケージList {
    /// @explain @contract `packages` の全部のパッケージを、`resolve` の解決した依存つきで読む。パッケージに `resolve` の項目が無いときは断る(依存が無いのと見分けられないため)。
    pub(super) fn try_fromメタデータ(メタデータ: &Cargoのメタデータ) -> Result<Self, 外部の道具の呼び出しError> {
        let メンバーid = メタデータ.try_配列("/workspace_members")?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
        let パッケージの値list = メタデータ.try_配列("/packages")?;
        let mut 識別の表 = BTreeMap::new();
        for 値 in パッケージの値list {
            識別の表.insert(Self::try_文字列の項目(値, "id")?, Self::try_読む識別(値)?);
        }
        let ノードの表 = メタデータ.try_配列("/resolve/nodes")?.iter().filter_map(|ノード| Some((ノード.get("id")?.as_str()?, ノード))).collect::<BTreeMap<_, _>>();
        let mut パッケージlist = Vec::new();
        for 値 in パッケージの値list {
            let id = Self::try_文字列の項目(値, "id")?;
            let 識別 = Self::try_読む識別(値)?;
            let ノード = ノードの表.get(id).ok_or_else(|| Cargoのメタデータ::読めない(&format!("{識別} の resolve の項目が無い")))?;
            パッケージlist.push(ワークスペースのパッケージ::new(
                識別,
                メンバーid.contains(id),
                Self::try_読む実行ファイルの名前list(値)?,
                Self::try_読む通常の依存list(ノード, &識別の表)?,
            ));
        }
        Ok(Self(パッケージlist))
    }

    pub(super) fn find名前のパッケージ(&self, 名前: &str) -> Option<&ワークスペースのパッケージ> {
        self.0.iter().find(|パッケージ| パッケージ.識別().名前() == 名前)
    }

    pub(super) fn find識別のパッケージ(&self, 識別: &解決したパッケージ) -> Option<&ワークスペースのパッケージ> {
        self.0.iter().find(|パッケージ| パッケージ.識別() == 識別)
    }

    fn try_文字列の項目<'値>(値: &'値 Value, 鍵: &str) -> Result<&'値 str, 外部の道具の呼び出しError> {
        値.get(鍵).and_then(Value::as_str).ok_or_else(|| Cargoのメタデータ::読めない(&format!("packages の項目に {鍵} の文字列が無い")))
    }

    fn try_読む識別(値: &Value) -> Result<解決したパッケージ, 外部の道具の呼び出しError> {
        Ok(解決したパッケージ::new(Self::try_文字列の項目(値, "name")?.to_string(), Self::try_文字列の項目(値, "version")?.to_string()))
    }

    fn try_読む実行ファイルの名前list(値: &Value) -> Result<Vec<String>, 外部の道具の呼び出しError> {
        let ターゲットlist = 値.get("targets").and_then(Value::as_array).ok_or_else(|| Cargoのメタデータ::読めない("packages の項目に targets の配列が無い"))?;
        let 実行ファイルのターゲット = ターゲットlist
            .iter()
            .filter(|ターゲット| ターゲット.get("kind").and_then(Value::as_array).is_some_and(|種類list| 種類list.iter().any(|種類| 種類.as_str() == Some("bin"))));
        実行ファイルのターゲット.map(|ターゲット| Self::try_文字列の項目(ターゲット, "name").map(str::to_string)).collect()
    }

    fn try_読む通常の依存list(ノード: &Value, 識別の表: &BTreeMap<&str, 解決したパッケージ>) -> Result<Vec<解決したパッケージ>, 外部の道具の呼び出しError> {
        let 依存list = ノード.get("deps").and_then(Value::as_array).ok_or_else(|| Cargoのメタデータ::読めない("resolve の項目に deps の配列が無い"))?;
        let mut 通常の依存list = Vec::new();
        for 依存 in 依存list {
            let 種類list = 依存.get("dep_kinds").and_then(Value::as_array).ok_or_else(|| Cargoのメタデータ::読めない("resolve の依存に dep_kinds の配列が無い"))?;
            if 種類list.iter().any(|種類| 種類.get("kind").is_some_and(Value::is_null)) {
                let 依存のid = Self::try_文字列の項目(依存, "pkg")?;
                通常の依存list.push(識別の表.get(依存のid).ok_or_else(|| Cargoのメタデータ::読めない(&format!("依存 {依存のid} が packages に無い")))?.clone());
            }
        }
        Ok(通常の依存list)
    }
}
