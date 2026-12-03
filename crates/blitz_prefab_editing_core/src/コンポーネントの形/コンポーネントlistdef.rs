//! コンポーネントList: Transform付きゲームオブジェクト1つが持つ、コンポーネントの並び。同じ種類のコンポーネントを2つ以上持たない。並びの順は付けた順であり、インスペクターの並びの順になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

use blitz_game_catalog::ゲームのコンポーネントの不変の識別子;

use super::{ゲームのコンポーネント, コンポーネント, コンポーネントKind, 形のコンポーネント};

/// コンポーネントListとは、Transform付きゲームオブジェクト1つが持つコンポーネントを、付けた順に並べたもののことである。同じ種類のコンポーネントを2つ以上持たない。既定の値は空である。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct コンポーネントList(Vec<コンポーネント>);

impl M不変Data for コンポーネントList {}
impl MValueObject for コンポーネントList {}

/// コンポーネントListの生成Errorとは、コンポーネントの並びからコンポーネントListを作れなかった理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum コンポーネントListの生成Error {
    /// 同じ種類のコンポーネントを2つ以上持とうとした。
    #[error("同じ種類のコンポーネント({種類:?})を2つ以上持てない")]
    同じ種類が重なる {
        /// 重なった種類。
        種類: コンポーネントKind,
    },
}

impl M不変Data for コンポーネントListの生成Error {}
impl MValueObject for コンポーネントListの生成Error {}

impl コンポーネントList {
    /// コンポーネントの並びから作る。同じ種類が2つ以上あれば断る。
    pub fn try_fromコンポーネントlist(コンポーネントlist: Vec<コンポーネント>) -> Result<Self, コンポーネントListの生成Error> {
        let mut 作るlist = Self::default();
        for コンポーネント in コンポーネントlist {
            作るlist = 作るlist.try_with足した(コンポーネント)?;
        }
        Ok(作るlist)
    }

    // コンポーネント1つだけの並び。種類が重なることは無い。
    pub(crate) fn fromコンポーネント1つ(コンポーネント: コンポーネント) -> Self {
        Self(vec![コンポーネント])
    }

    /// 付けた順のコンポーネント。
    pub fn コンポーネントlist(&self) -> &[コンポーネント] {
        &self.0
    }

    /// 名指した種類のコンポーネント。持っていなければ None を返す。
    pub fn find(&self, 種類: &コンポーネントKind) -> Option<&コンポーネント> {
        self.0.iter().find(|コンポーネント| コンポーネント.種類が同じか(種類))
    }

    /// 名指した識別子のゲームのコンポーネント。持っていなければ None を返す。
    pub fn findゲームのコンポーネント(&self, 識別子: &ゲームのコンポーネントの不変の識別子) -> Option<&ゲームのコンポーネント> {
        self.0.iter().filter_map(コンポーネント::findゲームのコンポーネント).find(|ゲームのコンポーネント| ゲームのコンポーネント.識別子() == 識別子)
    }

    /// 形のコンポーネント。画面が映す形を決めるときに使う。持っていなければ None を返す。
    pub fn find形のコンポーネント(&self) -> Option<&形のコンポーネント> {
        self.0.iter().find_map(コンポーネント::find形のコンポーネント)
    }

    /// 全部のコンポーネントが指す形。同じ形を2回以上返すことがある。
    pub fn iter指す形(&self) -> impl Iterator<Item = 形の識別子> + '_ {
        self.0.iter().flat_map(|コンポーネント| コンポーネント.指す形list().iter().copied())
    }

    /// 末尾にコンポーネントを足した並び。同じ種類をすでに持っていれば断る。
    pub fn try_with足した(&self, コンポーネント: コンポーネント) -> Result<Self, コンポーネントListの生成Error> {
        let 種類 = コンポーネント.種類();
        if self.find(&種類).is_some() {
            return Err(コンポーネントListの生成Error::同じ種類が重なる { 種類 });
        }
        let mut 足した後 = self.0.clone();
        足した後.push(コンポーネント);
        Ok(Self(足した後))
    }

    /// 名指した種類のコンポーネントを外した並び。持っていなければ None を返す。
    pub fn with種類のコンポーネントを外した(&self, 種類: &コンポーネントKind) -> Option<Self> {
        self.find(種類)?;
        Some(Self(self.0.iter().filter(|コンポーネント| !コンポーネント.種類が同じか(種類)).cloned().collect()))
    }

    // 同じ識別子のゲームのコンポーネントを、並びの同じ位置で置き換えた並び。持っていなければ None を返す。
    pub(crate) fn findゲームのコンポーネントを置き換えたlist(&self, 置き換える: ゲームのコンポーネント) -> Option<Self> {
        let 位置 = self.0.iter().position(|コンポーネント| コンポーネント.findゲームのコンポーネント().is_some_and(|今| 今.識別子() == 置き換える.識別子()))?;
        let mut 置き換えた後 = self.0.clone();
        置き換えた後[位置] = コンポーネント::ゲーム(置き換える);
        Some(Self(置き換えた後))
    }

    // 指す形を、渡した対応で置き換えた並び。部分木を複製するときに使う。
    #[must_use]
    pub(crate) fn with指す形を置き換えた(&self, 置き換え: impl Fn(形の識別子) -> 形の識別子) -> Self {
        Self(self.0.iter().map(|コンポーネント| コンポーネント.with指す形を置き換えた(&置き換え)).collect())
    }
}
