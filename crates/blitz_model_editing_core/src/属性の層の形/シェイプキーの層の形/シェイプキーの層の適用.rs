//! 同じ控えた形の対応を共有し、シェイプキーの順に変位を足す。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 層の値は `シェイプキーの層def.rs` が持ち、このファイルは入力メッシュと強さの当て方から層の計算の結果を返す。
use super::変位の写し直しdef::変位の写し直し;
use super::当て先の数えdef::当て先の数え;
use super::{シェイプキーの層, シェイプキーの強さの当て方};
use crate::{位相つきのメッシュ, 層の状態, 層の計算の結果};
use blitz_math::変位;
use std::collections::HashMap;
use std::sync::Arc;

impl シェイプキーの層 {
    pub(in crate::属性の層の形) fn apply(&self, 入力: &Arc<位相つきのメッシュ>, 強さの当て方: シェイプキーの強さの当て方) -> 層の計算の結果 {
        let mut 対応map = HashMap::new();
        let mut 変位の和 = Vec::new();
        let mut 数え = 当て先の数え::default();
        for 対象のシェイプキー in self.iterシェイプキー() {
            let Some(控え) = 対象のシェイプキー.控え() else { continue };
            let 元の変位list = 控え.変位list();
            let 写し直し = 対応map.entry(Arc::as_ptr(控え.形())).or_insert_with(|| 変位の写し直し::from形と入力(控え.形(), 入力));
            let 掛ける強さ = 強さの当て方.find掛ける強さ(対象のシェイプキー.強さ());
            if 掛ける強さ.is_some() && 変位の和.is_empty() {
                変位の和.resize(入力.頂点list().len(), 変位::零());
            }
            match 写し直し {
                変位の写し直し::同じ形 => {
                    数え.add対応の数(元の変位list, std::iter::repeat(true));
                    if let Some(強さ) = 掛ける強さ {
                        for (和, 値) in 変位の和.iter_mut().zip(元の変位list) {
                            *和 = *和 + 値.比で伸ばす(強さ.値());
                        }
                    }
                }
                変位の写し直し::写し直す(対応) => {
                    数え.add対応の数(元の変位list, 対応.iter対応済みか());
                    if let Some(強さ) = 掛ける強さ {
                        for (和, 値) in 変位の和.iter_mut().zip(対応.iter写し直した変位(元の変位list)) {
                            *和 = *和 + 値.比で伸ばす(強さ.値());
                        }
                    }
                }
            }
        }
        let 状態 = 数え.calc層の状態();
        if 変位の和.iter().all(|値| *値 == 変位::零()) {
            return 層の計算の結果::from入力のまま(入力, 状態);
        }
        match 入力.try_with変位を足した(&変位の和) {
            Ok(形) => 層の計算の結果::from共有メッシュと状態(Arc::new(形), 状態),
            Err(_) => 層の計算の結果::from入力のまま(入力, 層の状態::計算した位置が表せない),
        }
    }
}
