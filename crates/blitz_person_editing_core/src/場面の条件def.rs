//! 場面の条件: 会話の場面が合う進行(章と時間帯)の指定。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::{時間帯の名前, 時間帯の指定, 時間帯の番号, 章の名前, 章の番号, 章の番号の範囲, 解いた進行の条件, 進行の定義};

use crate::{場面の条件の誤り, 章の範囲};

/// 場面の条件とは、会話の場面を有効にする章の範囲と時間帯の List を持つ値のことである。指定を省いた項目は、どの章・どの時間帯でも条件を満たすものとして扱う。名前を進行の定義の番号へ解く処理は人物のフォルダーを読むときに行い、この値は名前で書いた条件のデータだけを持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 場面の条件 {
    章: 章の範囲,
    時間帯list: Vec<時間帯の名前>,
}

impl M不変Data for 場面の条件 {}
impl MValueObject for 場面の条件 {}

impl 場面の条件 {
    /// 章の範囲を置き換えた条件。
    #[must_use]
    pub fn with章(self, 章: 章の範囲) -> Self {
        Self { 章, ..self }
    }

    /// 時間帯の List を置き換えた場面の条件。空の List は、どの時間帯でも条件を満たすことを表す。
    #[must_use]
    pub fn with時間帯list(self, 時間帯list: Vec<時間帯の名前>) -> Self {
        Self { 時間帯list, ..self }
    }

    /// 章の範囲。
    pub fn 章(&self) -> &章の範囲 {
        &self.章
    }

    /// 時間帯の List。空ならどの時間帯でも条件を満たす。
    pub fn 時間帯list(&self) -> &[時間帯の名前] {
        &self.時間帯list
    }

    // 名前を進行の定義の番号へ解く。解けない名前と逆向きの章の範囲を、書いた順に全部返す。
    pub(crate) fn try_解く(&self, 定義: &進行の定義) -> Result<解いた進行の条件, Vec<場面の条件の誤り>> {
        let mut 誤りlist = Vec::new();
        let 始まり = self.章.始まりの章().and_then(|名前| 章の番号を探す(定義, 名前, 場面の条件の誤り::始まりの章が進行の定義に無い, &mut 誤りlist));
        let 終わり = self.章.終わりの章().and_then(|名前| 章の番号を探す(定義, 名前, 場面の条件の誤り::終わりの章が進行の定義に無い, &mut 誤りlist));
        let 時間帯の番号list = self.時間帯list.iter().filter_map(|名前| 時間帯の番号を探す(定義, 名前, &mut 誤りlist)).collect::<Vec<_>>();
        let 章の範囲 = 章の番号の範囲::try_new(始まり, 終わり);
        if let (Err(_), Some(始まりの名前), Some(終わりの名前)) = (&章の範囲, self.章.始まりの章(), self.章.終わりの章()) {
            誤りlist.push(場面の条件の誤り::始まりの章が終わりの章より後 {
                始まり: 始まりの名前.clone(),
                終わり: 終わりの名前.clone(),
            });
        }
        let 時間帯の指定 = if self.時間帯list.is_empty() { Ok(時間帯の指定::どの時間帯でもよい()) } else { 時間帯の指定::try_from番号list(時間帯の番号list) };
        match (章の範囲, 時間帯の指定) {
            (Ok(章の範囲), Ok(時間帯の指定)) if 誤りlist.is_empty() => Ok(解いた進行の条件::new(章の範囲, 時間帯の指定)),
            _ => Err(誤りlist),
        }
    }
}

// 章の名前の番号を探す。無ければ、渡された選択肢で誤りを加える。
fn 章の番号を探す(定義: &進行の定義, 名前: &章の名前, 誤りにする: fn(章の名前) -> 場面の条件の誤り, 誤りlist: &mut Vec<場面の条件の誤り>) -> Option<章の番号> {
    let 番号 = 定義.find章の番号(名前);
    if 番号.is_none() {
        誤りlist.push(誤りにする(名前.clone()));
    }
    番号
}

// 時間帯の名前の番号を探す。無ければ、誤りを加える。
fn 時間帯の番号を探す(定義: &進行の定義, 名前: &時間帯の名前, 誤りlist: &mut Vec<場面の条件の誤り>) -> Option<時間帯の番号> {
    let 番号 = 定義.find時間帯の番号(名前);
    if 番号.is_none() {
        誤りlist.push(場面の条件の誤り::時間帯が進行の定義に無い(名前.clone()));
    }
    番号
}
