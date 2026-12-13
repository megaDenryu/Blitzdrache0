//! 決めた物の欄のパネルMap: 決めた物のインスペクターごとに、欄のパネル(欄のListと確定前の値)を持つ。
//! 決めた物のインスペクターは、選んでいるものと関係なく欄を出すため、付いて行くインスペクターの欄とは別に、物ごとに欄のListと確定前の値を持つ。物のキーはファイルの識別子を含み、ファイルが替わると別の物になる。
//! 欄のListは、層6が決めた物を足すときとファイルが変わったときに作り直して渡す。物が今のファイルに無いか別のファイルの物なら、欄のListは空であり、道具は「世界に無い」と答える。

use std::collections::HashMap;
use std::sync::Arc;

use blitz_chunk_editing_core::{世界のファイル, 選んでいる配置情報, 配置情報の欄};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイル;
use blitz_editor_view::{ファイルの中の物, 欄の操作};

use super::{配置情報のパネルの変更, 配置情報の欄List, 配置情報の欄のパネル};

/// 決めた物の欄のパネルMapとは、インスペクターの対象に決めた物ごとの、インスペクターに出す欄のパネルを保持するMapのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 決めた物の欄のパネルMap {
    欄のパネルmap: HashMap<ファイルの中の物<選んでいる配置情報>, 配置情報の欄のパネル>,
}

impl M不変Data for 決めた物の欄のパネルMap {}
impl MValueObject for 決めた物の欄のパネルMap {}

impl 決めた物の欄のパネルMap {
    /// 決めた物の欄のパネル。欄のListを渡していなければ無い。
    pub fn find欄のパネル(&self, 決めた物: &ファイルの中の物<選んでいる配置情報>) -> Option<&配置情報の欄のパネル> {
        self.欄のパネルmap.get(決めた物)
    }

    /// 決めた物の欄のListを、今開いているファイルから作る。物が別のファイルの物か、今のファイルに無ければ、欄は空である。
    pub fn calc欄list(決めた物: &ファイルの中の物<選んでいる配置情報>, 開いたファイル: Option<&開いている編集ファイル<世界のファイル>>) -> 配置情報の欄List {
        配置情報の欄List::from決めた物とファイル(決めた物, 開いたファイル)
    }

    /// 決めた物の欄のListを作って渡す変更。
    pub fn calc欄を渡す変更(決めた物: ファイルの中の物<選んでいる配置情報>, 開いたファイル: Option<&開いている編集ファイル<世界のファイル>>) -> 配置情報のパネルの変更 {
        let 欄list = Arc::new(Self::calc欄list(&決めた物, 開いたファイル));
        配置情報のパネルの変更::決めた物の欄listの受け取り { 決めた物, 欄list }
    }

    /// 持っている決めた物のうち、今のファイルから作り直した欄のListが持っているListと違うものを渡す変更のList。変わらないものは含めない。
    pub fn calc欄を渡す変更list(&self, 開いたファイル: Option<&開いている編集ファイル<世界のファイル>>) -> Vec<配置情報のパネルの変更> {
        self.欄のパネルmap.iter().filter_map(|(物, 欄)| Self::欄を作り直した変更(物, 欄, 開いたファイル)).collect()
    }

    // 決めた物の欄のListを今のファイルから作り直し、持っているListと違えば渡す変更にする。
    fn 欄を作り直した変更(
        決めた物: &ファイルの中の物<選んでいる配置情報>, 今の欄: &配置情報の欄のパネル, 開いたファイル: Option<&開いている編集ファイル<世界のファイル>>
    ) -> Option<配置情報のパネルの変更> {
        let 欄list = Self::calc欄list(決めた物, 開いたファイル);
        (今の欄.欄list() != &欄list).then(|| 配置情報のパネルの変更::決めた物の欄listの受け取り {
            決めた物: 決めた物.clone(),
            欄list: Arc::new(欄list),
        })
    }

    /// 決めた物の欄のListを替えた値。足していない物なら足す。確定前の値は、欄のListの対象が同じなら残る。
    #[must_use]
    pub fn with欄list(&self, 決めた物: ファイルの中の物<選んでいる配置情報>, 欄list: Arc<配置情報の欄List>) -> Self {
        let 欄 = self.欄のパネルmap.get(&決めた物).cloned().unwrap_or_default().with欄list(欄list);
        self.with欄のパネル(決めた物, 欄)
    }

    /// 決めた物の欄のパネルを外した値。
    #[must_use]
    pub fn with欄を外した(&self, 決めた物: &ファイルの中の物<選んでいる配置情報>) -> Self {
        let mut 欄のパネルmap = self.欄のパネルmap.clone();
        欄のパネルmap.remove(決めた物);
        Self { 欄のパネルmap }
    }

    /// 欄の操作を、決めた物の欄のパネルへ当てた値。欄のパネルを持っていなければ(外した後に届いた操作)変えない。
    #[must_use]
    pub fn with欄の操作を当てた(&self, 決めた物: &ファイルの中の物<選んでいる配置情報>, 操作: &欄の操作<配置情報の欄>) -> Self {
        match self.欄のパネルmap.get(決めた物) {
            Some(欄) => self.with欄のパネル(決めた物.clone(), 欄.apply欄の操作(操作)),
            None => self.clone(),
        }
    }

    // 決めた物の欄のパネルを持ち替えた値。
    fn with欄のパネル(&self, 決めた物: ファイルの中の物<選んでいる配置情報>, 欄: 配置情報の欄のパネル) -> Self {
        let mut 欄のパネルmap = self.欄のパネルmap.clone();
        欄のパネルmap.insert(決めた物, 欄);
        Self { 欄のパネルmap }
    }
}
