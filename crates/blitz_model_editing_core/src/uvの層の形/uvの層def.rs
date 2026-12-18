//! @explain UVの層: 面の角の UV を編集し、編集の結果を、控えた形と面の角ごとの UV の列として持つ操作の層の中身。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::UVの層の生成Error;
use crate::属性の層の形::控えた形;
use crate::{位相つきのメッシュ, 面の角のUV, 面の角のUVList};

/// @explain @contract UVの層とは、面の角の UV を編集し、編集の結果を、UV を置いた時点の形(控えた形)と、その形の面の角の並び順に並べた UV の列として持つ操作の層の中身のことである。
/// 既定の値は空の層(形に面が無い)であり、層を足すコマンドで足す UV の層である。空の層は入力をそのまま渡す(下に UV の層があれば、その値が結果のメッシュに残るが、UV を編集するコマンドと UV のパネルは、それをこの層が置いた UV として扱わない)。中身は、UV を投影するコマンドと UV を動かすコマンドだけが書き換える。
/// 形と UV の列はどちらも `Arc` で持つ。ストロークのように積み重ねの層の列を毎フレーム複製するときと、結果を作った層が UV の層を持つときに、中身を複製しないためである。
#[derive(Debug, Clone, Default)]
pub struct UVの層 {
    形: Arc<控えた形>,
    uvlist: Arc<面の角のUVList>,
}

impl M不変Data for UVの層 {}
impl MValueObject for UVの層 {}

// @explain 形と UV の列は、それぞれ同じ `Arc` なら中身を比べない(形も UV の列も大きく、層の列を複製した層どうしは `Arc` を共有するため)。違う `Arc` なら中身を比べる。
impl PartialEq for UVの層 {
    fn eq(&self, 他: &Self) -> bool {
        (Arc::ptr_eq(&self.形, &他.形) || self.形 == 他.形) && (Arc::ptr_eq(&self.uvlist, &他.uvlist) || self.uvlist == 他.uvlist)
    }
}

impl UVの層 {
    // @contract @explain 他の層と、形と UV の列の両方で同じ `Arc` を共有しているか。共有していれば値はビットまで同じである。前の計算の結果を使い回すときに、層が同じかをこれで決める。中身が同じでも `Arc` が違えば偽を返す(`f32` の `==` は 0.0 と -0.0 を同じと見るので、中身の比較ではビットまで同じとは言えないため)。
    pub(crate) fn 同じ控えとuvを共有しているか(&self, 他: &Self) -> bool {
        Arc::ptr_eq(&self.形, &他.形) && Arc::ptr_eq(&self.uvlist, &他.uvlist)
    }

    /// @explain UV をまだ置いていない空の層か。控えた形に面が無ければ空である。
    pub fn 空か(&self) -> bool {
        self.形.面list().is_empty()
    }

    // @explain @contract 形と UV の列が整合するかを確認して、UV の層を作る。UV の数が形の面の角の数と違えば断る。保存の形から読むときと、控えを取り直すときに使う。
    pub(crate) fn try_from形とuvlist(形: Arc<控えた形>, uvlist: Vec<面の角のUV>) -> Result<Self, UVの層の生成Error> {
        let 面の角の数 = 形.calc面の角の数();
        if uvlist.len() != 面の角の数 {
            return Err(UVの層の生成Error::UVの数が面の角の数と違う { uvの数: uvlist.len(), 面の角の数 });
        }
        Ok(Self {
            形,
            uvlist: Arc::new(面の角のUVList::from_uvlist(uvlist)),
        })
    }

    // @explain 控えた形の識別子を、同じ値を持つメッシュの識別子の実体へ揃えた UV の層。値は変わらない。ファイルを開いた直後に使う(`控えた形::with識別子の実体をメッシュへ揃えた`)。
    #[must_use]
    pub(crate) fn with識別子の実体をメッシュへ揃えた(&self, メッシュ: &位相つきのメッシュ) -> Self {
        Self {
            形: Arc::new(self.形.with識別子の実体をメッシュへ揃えた(メッシュ)),
            uvlist: self.uvlist.clone(),
        }
    }

    // @explain 控えた形。
    pub(crate) fn 形(&self) -> &Arc<控えた形> {
        &self.形
    }

    // @contract 面の角ごとの UV の列。控えた形の面の角の並び順である。
    pub(crate) fn uvlist(&self) -> &[面の角のUV] {
        self.uvlist.uvlist()
    }

    pub(super) fn 共有しているuvlist(&self) -> &Arc<面の角のUVList> {
        &self.uvlist
    }

    // @explain @contract 今の入力と UV の列で控えを取り直した UV の層。入力が控えた形と識別子の実体まで同じ形なら、前の形の `Arc` を共有する。中身だけが同じ(ファイルを開き直した後など)なら、入力の識別子で作り直し、次からの形の比較をポインタの比較にする。
    // 前提: UV の列の長さが、入力の面の角の数に等しい。破れていればプログラムの誤りとして panic する。
    #[must_use]
    pub(crate) fn with控えを取り直した(&self, 入力: &位相つきのメッシュ, uvlist: Vec<面の角のUV>) -> Self {
        let 形 = if self.形.メッシュと識別子の実体まで同じ形か(入力) {
            Arc::clone(&self.形)
        } else {
            Arc::new(控えた形::fromメッシュ(入力))
        };
        match Self::try_from形とuvlist(形, uvlist) {
            Ok(層) => 層,
            Err(理由) => panic!("控えを取り直す UV の列は、入力の面の角の数と同じ長さのはずである(破れたのはバグである): {理由}"),
        }
    }
}
