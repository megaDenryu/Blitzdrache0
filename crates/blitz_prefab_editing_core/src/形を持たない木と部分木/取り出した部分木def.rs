//! @proof @purpose @contract @see 取り出した部分木: 形を持たない木から、識別子を保って取り出した部分木の値と、それを木から消す・木へ差し込むノードの差し替えの列の計算。
//! シーンのファイルが、物をチャンクの境の外へ動かしたときに、同じ識別子のまま別のチャンクの部分木へ移すのに使う(`_doc/設計/シーン構造の実装の設計.md` の判断3の4と判断5)。作れるのは形を持たない木だけなので、部分木のどのノードも形を指さない。

use blitz_design::{MValueObject, M不変Data};

use super::{部分木のtakeError, 部分木の差し込みError};
use crate::木の形::{ノードの差し替え, 木のノード};
use crate::{ゲームオブジェクト, ゲームオブジェクトの木, ゲームオブジェクトの識別子, ローカル変換, 兄弟の中の添字};

/// @proof 取り出した部分木とは、形を持たない木から取り出した、部分木の根と、根から深さ優先の先行順に並べたノードと、部分木の高さの組のことである。識別子は取り出す前のまま持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 取り出した部分木 {
    根: ゲームオブジェクトの識別子,
    ノードlist: Vec<(ゲームオブジェクトの識別子, 木のノード)>, // 先行順。先頭が根であり、根の親は取り出す前の親のまま持つ
    高さ: usize,                                               // 根から一番深い子孫までのエッジの数
}

impl M不変Data for 取り出した部分木 {}
impl MValueObject for 取り出した部分木 {}

impl 取り出した部分木 {
    pub fn 根の識別子(&self) -> ゲームオブジェクトの識別子 {
        self.根
    }

    pub fn 根のゲームオブジェクト(&self) -> &ゲームオブジェクト {
        self.根のノード().ゲームオブジェクト()
    }

    /// @explain 部分木のノードの数(根を含む)。
    pub fn ノードの数(&self) -> usize {
        self.ノードlist.len()
    }

    /// @explain @contract @purpose 根のローカル変換を置き換えた部分木。根がローカル変換を持たない種類(整理用)なら None を返す。境を越えて移すときに、移った先の原点から測り直したローカル変換を入れるのに使う。
    #[must_use]
    pub fn with根のローカル変換(&self, ローカル変換: ローカル変換) -> Option<Self> {
        let 根のゲームオブジェクト = self.根のゲームオブジェクト().withローカル変換(ローカル変換)?;
        let mut ノードlist = self.ノードlist.clone();
        let (_, 根のノード) = ノードlist.first_mut()?;
        *根のノード = 根のノード.withゲームオブジェクト(根のゲームオブジェクト);
        Some(Self { ノードlist, ..self.clone() })
    }

    // @explain 木から、名指したゲームオブジェクトを根とする部分木を取り出す。取り出した部分木と、木から部分木を消し、親の子の列から根を外す差し替えの列を返す。
    pub(super) fn try_from木(木: &ゲームオブジェクトの木, 根: ゲームオブジェクトの識別子) -> Result<(Self, Vec<ノードの差し替え>), 部分木のtakeError> {
        let ノード = 木.findノード(根).ok_or(部分木のtakeError::ゲームオブジェクトが無い(根))?;
        let 親 = ノード.親().ok_or(部分木のtakeError::根は取り出せない)?;
        let Some(親のノード) = 木.findノード(親) else {
            panic!("ゲームオブジェクト{}の親{}は木にある(木の不変条件。破れたのはバグである)", 根.番号(), 親.番号());
        };
        let 識別子list = 木.calc部分木の識別子list(根);
        let ノードlist = 識別子list.iter().filter_map(|識別子| 木.findノード(*識別子).map(|ノード| (*識別子, ノード.clone()))).collect();
        let mut 差し替えlist: Vec<ノードの差し替え> = 識別子list.into_iter().map(|識別子| ノードの差し替え { 識別子, ノード: None }).collect();
        let 残す子list = 親のノード.子list().iter().copied().filter(|子| *子 != 根).collect();
        差し替えlist.push(ノードの差し替え {
            識別子: 親,
            ノード: Some(親のノード.with子list(残す子list)),
        });
        let 部分木 = Self {
            根, ノードlist, 高さ: 木.calc部分木の高さ(根)
        };
        Ok((部分木, 差し替えlist))
    }

    // @explain @contract 部分木を、識別子を保ったまま木の親の子の列の位置へ差し込む差し替えの列。親の有無と子を持てるか・位置・識別子の重なり・ノードの数と深さの上限を検査する。
    pub(super) fn try_to差し込む差し替えlist(
        &self, 木: &ゲームオブジェクトの木, 親: ゲームオブジェクトの識別子, 位置: 兄弟の中の添字
    ) -> Result<Vec<ノードの差し替え>, 部分木の差し込みError> {
        let 親のノード = 木.findノード(親).ok_or(部分木の差し込みError::親が無い(親))?;
        if !親のノード.ゲームオブジェクト().子を持てるか() {
            return Err(部分木の差し込みError::子を持てない親(親));
        }
        if 位置.添字() > 親のノード.子list().len() {
            return Err(部分木の差し込みError::位置が範囲の外 {
                添字: 位置.添字(),
                上限: 親のノード.子list().len(),
            });
        }
        if let Some((重なる識別子, _)) = self.ノードlist.iter().find(|(識別子, _)| 木.findノード(*識別子).is_some()) {
            return Err(部分木の差し込みError::識別子が重なる(*重なる識別子));
        }
        if 木.ノードの数().saturating_add(self.ノードlist.len()) > ゲームオブジェクトの木::ノードの数の上限 {
            return Err(部分木の差し込みError::多すぎる {
                上限: ゲームオブジェクトの木::ノードの数の上限,
            });
        }
        let 親の深さ = 木.calc深さ(親).unwrap_or_default();
        if 親の深さ.saturating_add(1).saturating_add(self.高さ) > ゲームオブジェクトの木::深さの上限 {
            return Err(部分木の差し込みError::深すぎる {
                上限: ゲームオブジェクトの木::深さの上限
            });
        }
        let mut 子list = 親のノード.子list().to_vec();
        子list.insert(位置.添字(), self.根);
        let mut 差し替えlist: Vec<ノードの差し替え> = self
            .ノードlist
            .iter()
            .map(|(識別子, ノード)| ノードの差し替え {
                識別子: *識別子,
                ノード: Some(if *識別子 == self.根 { ノード.with親(親) } else { ノード.clone() }),
            })
            .collect();
        差し替えlist.push(ノードの差し替え {
            識別子: 親,
            ノード: Some(親のノード.with子list(子list)),
        });
        Ok(差し替えlist)
    }

    fn 根のノード(&self) -> &木のノード {
        match self.ノードlist.first() {
            Some((_, ノード)) => ノード,
            None => panic!("取り出した部分木は根のノードを先頭に持つ(破れたのはバグである)"),
        }
    }
}
