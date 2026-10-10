//! 建物外形カタログ1冊の内容を、利用前に全件検証する。

use std::collections::HashSet;

use super::{建物外形カタログ, 建物外形カタログの現在の形式版, 建物外形カタログ読み込みError, 建物外形定義};

impl 建物外形カタログ {
    pub(super) fn check(&self) -> Result<(), 建物外形カタログ読み込みError> {
        if self.形式版 != 建物外形カタログの現在の形式版 {
            return Err(建物外形カタログ読み込みError::未対応の形式版 {
                実際: self.形式版,
                対応: 建物外形カタログの現在の形式版,
            });
        }
        let mut 識別子一覧 = HashSet::new();
        for 定義 in &self.建物定義一覧 {
            check定義(定義, &mut 識別子一覧)?;
        }
        Ok(())
    }
}

fn check定義(定義: &建物外形定義, 識別子一覧: &mut HashSet<String>) -> Result<(), 建物外形カタログ読み込みError> {
    if !識別子一覧.insert(定義.識別子.文字列().to_string()) {
        return Err(検証不正のエラーを作る(format!("建物識別子が重複している: {:?}", 定義.識別子)));
    }
    if 定義.表示名.is_empty() || 定義.部品の識別子一覧.is_empty() {
        return Err(検証不正のエラーを作る(format!("{}の表示名または部品一覧が空である", 定義.識別子)));
    }
    if 定義.ベイ.横 == 0 || 定義.ベイ.奥 == 0 || 定義.ベイ.階 == 0 {
        return Err(検証不正のエラーを作る(format!("{}のベイ構造に0が含まれる", 定義.識別子)));
    }
    if !入口方向を利用できるか(定義) {
        return Err(検証不正のエラーを作る(format!("{}の入口方向が不正である", 定義.識別子)));
    }
    for 軸 in 0..3 {
        let 最小 = 定義.外接箱.最小[軸];
        let 最大 = 定義.外接箱.最大[軸];
        if !最小.is_finite() || !最大.is_finite() || 最小 > 最大 {
            return Err(検証不正のエラーを作る(format!("{}の外接箱が不正である", 定義.識別子)));
        }
    }
    Ok(())
}

fn 入口方向を利用できるか(定義: &建物外形定義) -> bool {
    let 入口 = 定義.入口のローカル方向;
    入口.x.is_finite() && 入口.z.is_finite() && (入口.x.powi(2) + 入口.z.powi(2)).sqrt() > 0.0
}

fn 検証不正のエラーを作る(説明: String) -> 建物外形カタログ読み込みError {
    建物外形カタログ読み込みError::内容が不正(説明)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 未対応の形式版を明示的に拒否する() {
        let カタログ = 建物外形カタログ { 形式版: 99, 建物定義一覧: Vec::new() };
        assert!(matches!(カタログ.check(), Err(建物外形カタログ読み込みError::未対応の形式版 { 実際: 99, .. })));
    }
}
