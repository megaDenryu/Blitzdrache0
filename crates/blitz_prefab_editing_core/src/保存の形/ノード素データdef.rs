// ノード素データ: 頭の JSON の木の部分の1件。深さ優先の先行順の列に並べ、各ノードは親の識別子を持つ(モデルの骨格の骨の列と同じ形式)。中身は種類ごとに、名前と、Transform付きならローカル変換の成分とコンポーネントの並びを持つ。
// 位置・回転・大きさの成分は、`blitz_math` の境界用の配列の順(x・y・z、x・y・z・w)で書く。回転は長さ1のまま書き、読むときに正規化し直さない。

use blitz_math::{クォータニオン, 位置, 軸ごとの倍率};
use blitz_model_editing_core::形の識別子;
use serde::{Deserialize, Serialize};

use super::プレハブの値の確認Error;
use crate::木の形::{先行順のノード, 木のノード};
use crate::{
    Transform付きゲームオブジェクト, ゲームオブジェクト, ゲームオブジェクトの名前, ゲームオブジェクトの識別子, コンポーネント, コンポーネントList, ローカル変換, 形のコンポーネント, 整理用ゲームオブジェクト
};

#[derive(Serialize, Deserialize)]
pub(super) struct ノード素データ {
    識別子: u32,
    親: Option<u32>,
    名前: String,
    中身: 中身素データ,
}

#[derive(Serialize, Deserialize)]
enum 中身素データ {
    整理用,
    Transform付き {
        位置: [f32; 3],
        回転: [f32; 4],
        大きさ: [f32; 3],
        コンポーネントlist: Vec<コンポーネント素データ>,
    },
}

#[derive(Serialize, Deserialize)]
enum コンポーネント素データ {
    形 { 形: u32 },
}

impl ノード素データ {
    pub(super) fn from識別子とノード(識別子: ゲームオブジェクトの識別子, ノード: &木のノード) -> Self {
        let 中身 = match ノード.ゲームオブジェクト() {
            ゲームオブジェクト::整理用(_) => 中身素データ::整理用,
            ゲームオブジェクト::Transform付き(transform付き) => 中身素データ::Transform付き {
                位置: transform付き.ローカル変換().位置().境界用xyz配列(),
                回転: transform付き.ローカル変換().回転().境界用xyzw配列(),
                大きさ: transform付き.ローカル変換().大きさ().境界用xyz配列(),
                コンポーネントlist: transform付き.コンポーネントlist().コンポーネントlist().iter().map(コンポーネント素データ::fromコンポーネント).collect(),
            },
        };
        Self {
            識別子: 識別子.番号(),
            親: ノード.親().map(|親| 親.番号()),
            名前: ノード.ゲームオブジェクト().名前().文字列().to_owned(),
            中身,
        }
    }

    // 値を確認して、先行順のノードにする。木の不変条件は、列から木を作るときに確かめる。
    pub(super) fn try_into先行順のノード(self) -> Result<先行順のノード, プレハブの値の確認Error> {
        let 識別子 = ゲームオブジェクトの識別子::from番号(self.識別子);
        let 名前 = ゲームオブジェクトの名前::try_from文字列(&self.名前)?;
        let ゲームオブジェクト = match self.中身 {
            中身素データ::整理用 => ゲームオブジェクト::整理用(整理用ゲームオブジェクト::from名前(名前)),
            中身素データ::Transform付き {
                位置, 回転, 大きさ, コンポーネントlist
            } => {
                let 使えない = |説明: String| プレハブの値の確認Error::ローカル変換が使えない {
                    ゲームオブジェクト: 識別子, 説明
                };
                let 位置 = 位置::try_from_xyz配列(位置).map_err(|理由| 使えない(format!("{理由:?}")))?;
                let 回転 = クォータニオン::try_from単位長のxyzw配列(回転).map_err(|理由| 使えない(format!("{理由:?}")))?;
                let 大きさ = 軸ごとの倍率::try_from_xyz配列(大きさ).map_err(|理由| 使えない(format!("{理由:?}")))?;
                let ローカル変換 = ローカル変換::try_from位置と回転と大きさ(位置, 回転, 大きさ).map_err(|理由| 使えない(理由.to_string()))?;
                let コンポーネントlist =
                    コンポーネントList::try_fromコンポーネントlist(コンポーネントlist.into_iter().map(コンポーネント素データ::intoコンポーネント).collect())
                        .map_err(|理由| プレハブの値の確認Error::コンポーネントが使えない {
                            ゲームオブジェクト: 識別子, 理由
                        })?;
                ゲームオブジェクト::Transform付き(Transform付きゲームオブジェクト::from名前とローカル変換とコンポーネントlist(名前, ローカル変換, コンポーネントlist))
            }
        };
        Ok(先行順のノード {
            識別子,
            親: self.親.map(ゲームオブジェクトの識別子::from番号),
            ゲームオブジェクト,
        })
    }
}

impl コンポーネント素データ {
    fn fromコンポーネント(コンポーネント: &コンポーネント) -> Self {
        match コンポーネント {
            コンポーネント::形(形のコンポーネント) => Self::形 {
                形: 形のコンポーネント.形().番号()
            },
        }
    }

    fn intoコンポーネント(self) -> コンポーネント {
        match self {
            Self::形 { 形 } => コンポーネント::形(形のコンポーネント::from形(形の識別子::from番号(形))),
        }
    }
}
