//! 同じ控えた形の対応を共有し、キーの順に変位を足す。
use super::シェイプキーの層;
use crate::位置による写し直し::変位の当て先;
use crate::{位相つきのメッシュ, 層の状態, 層の計算の結果};
use blitz_math::変位;
use std::collections::HashMap;
use std::sync::Arc;

impl シェイプキーの層 {
    pub(crate) fn apply(&self, 入力: &Arc<位相つきのメッシュ>, 零にするか: bool) -> 層の計算の結果 {
        let mut 対応map = HashMap::new();
        let mut 変位の和 = Vec::new();
        let mut 当てた数 = 0;
        let mut 失った数 = 0;
        for キー in self.iterシェイプキー() {
            let Some(控え) = &キー.控え else { continue };
            let 元 = 控え.変位list();
            let 対応 = 対応map.entry(Arc::as_ptr(控え.形())).or_insert_with(|| {
                (!控え.形().メッシュと同じ形か(入力)).then(|| {
                    let 対応list = 変位の当て先::calc対応list(控え.形(), 入力);
                    let mut 対応済み = vec![false; 元.len()];
                    for 対応 in &対応list {
                        対応.apply対応済み(&mut 対応済み);
                    }
                    (対応list, 対応済み)
                })
            });
            let 強さ = キー.強さ().値();
            let 足すか = !零にするか && 強さ != 0.0;
            if 足すか && 変位の和.is_empty() {
                変位の和.resize(入力.頂点list().len(), 変位::零());
            }
            if let Some((対応list, 対応済み)) = 対応.as_ref() {
                if 足すか {
                    for (和, 対応) in 変位の和.iter_mut().zip(対応list) {
                        *和 = *和 + 対応.calc変位(元).比で伸ばす(強さ);
                    }
                }
                for (値, &対応あり) in 元.iter().zip(対応済み) {
                    if *値 != 変位::零() {
                        if 対応あり {
                            当てた数 += 1usize;
                        } else {
                            失った数 += 1usize;
                        }
                    }
                }
            } else {
                当てた数 += 元.iter().filter(|値| **値 != 変位::零()).count();
                if 足すか {
                    for (和, 値) in 変位の和.iter_mut().zip(元.iter()) {
                        *和 = *和 + 値.比で伸ばす(強さ);
                    }
                }
            }
        }
        let 状態 = if 失った数 == 0 {
            層の状態::当てた
        } else if 当てた数 == 0 {
            層の状態::当て先の全部を失った
        } else {
            層の状態::当て先の一部を失った
        };
        if 変位の和.iter().all(|値| *値 == 変位::零()) {
            return 層の計算の結果::from入力のまま(入力, 状態);
        }
        match 入力.with変位を足した(&変位の和) {
            Ok(形) => 層の計算の結果::from共有メッシュと状態(Arc::new(形), 状態),
            Err(_) => 層の計算の結果::from入力のまま(入力, 層の状態::計算した位置が表せない),
        }
    }
}
