//! @explain スキンウェイトの控え: スキンの層が持つ、控えを取った時点の形と、頂点ごとのスキンウェイトの列。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{スキンウェイトの控えの生成Error, 控えた形};
use crate::スキンウェイトの形::頂点のスキンウェイトList;
use crate::{位相つきのメッシュ, 頂点のスキンウェイト};

/// @explain @contract @purpose スキンウェイトの控えとは、スキンの層が持つ、控えを取った時点の形(控えた形)と、その形の頂点の順の頂点ごとのスキンウェイトの列の組のことである。ウェイトの数は形の頂点の数に等しい。
/// 形とウェイトの列はどちらも `Arc` で持つ。下の層が変わっていないときの塗りでは前の形を共有し、取り消しの材料や仮計算のために積み重ねを複製するときは、参照の数を増やすだけで済み、ウェイトの列の中身まで複製しない。クレートの外へ公開しない(画面はメッシュの属性を読む)。非公開の内部構造(空間の索引など)は、写し直しの必要に応じて拡張してよい。
#[derive(Debug, Clone, Default)]
pub(crate) struct スキンウェイトの控え {
    形: Arc<控えた形>,
    ウェイトlist: Arc<頂点のスキンウェイトList>,
}

impl M不変Data for スキンウェイトの控え {}
impl MValueObject for スキンウェイトの控え {}

// @explain @purpose 形が同じ `Arc` なら、形の中身は比べない(形は大きく、塗りでは前の形を共有するため)。ウェイトの列も同じ `Arc` なら中身は比べない(積み重ねの複製が共有したものどうしを比べるため)。違う `Arc` なら中身を比べる。
impl PartialEq for スキンウェイトの控え {
    fn eq(&self, 他: &Self) -> bool {
        (Arc::ptr_eq(&self.形, &他.形) || self.形 == 他.形) && (Arc::ptr_eq(&self.ウェイトlist, &他.ウェイトlist) || self.ウェイトlist == 他.ウェイトlist)
    }
}

impl スキンウェイトの控え {
    pub(crate) fn 空か(&self) -> bool {
        self.形.頂点list().is_empty()
    }

    // @explain @contract 形とウェイトの列を確認して、控えを作る。ウェイトの数が形の頂点の数と違えば断る。
    pub(crate) fn try_from形とウェイトlist(形: Arc<控えた形>, ウェイトlist: Vec<頂点のスキンウェイト>) -> Result<Self, スキンウェイトの控えの生成Error> {
        let 頂点の数 = 形.頂点list().len();
        if ウェイトlist.len() != 頂点の数 {
            return Err(スキンウェイトの控えの生成Error::ウェイトの数が頂点の数と違う {
                ウェイトの数: ウェイトlist.len(), 頂点の数
            });
        }
        Ok(Self {
            形,
            ウェイトlist: Arc::new(頂点のスキンウェイトList::fromウェイトlist(ウェイトlist)),
        })
    }

    // @explain 形の識別子を、同じ値を持つメッシュの識別子の実体へ揃えた控え。ウェイトの列は共有する。値は変わらない。ファイルを開いた直後に使う(`控えた形::with識別子の実体をメッシュへ揃えた`)。
    #[must_use]
    pub(crate) fn with識別子の実体をメッシュへ揃えた(&self, メッシュ: &位相つきのメッシュ) -> Self {
        Self {
            形: Arc::new(self.形.with識別子の実体をメッシュへ揃えた(メッシュ)),
            ウェイトlist: Arc::clone(&self.ウェイトlist),
        }
    }

    // @explain 控えた形。
    pub(crate) fn 形(&self) -> &Arc<控えた形> {
        &self.形
    }

    // @explain 頂点ごとのスキンウェイトの列を、複製せずに共有するための `Arc`。属性へそのまま置くときに使う。
    pub(crate) fn 共有しているウェイトlist(&self) -> &Arc<頂点のスキンウェイトList> {
        &self.ウェイトlist
    }

    // @explain @contract 頂点ごとのスキンウェイトの列。控えた形の頂点の順である。
    pub(crate) fn ウェイトlist(&self) -> &[頂点のスキンウェイト] {
        self.ウェイトlist.ウェイトlist()
    }
}
