//! 箱の中の「選ぶ」が覚えた当て先を、またいだ鏡の元の側へ移す。
use crate::鏡像::当て先の書き換えdef::当て先の書き換え;
use crate::{層の識別子, 手動編集の層, 箱の中の操作, 選んだ要素};

impl 手動編集の層 {
    #[must_use]
    pub(crate) fn with鏡像の側の当て先を元の側へ移した(&self, またいだ鏡像の層list: &[層の識別子]) -> Self {
        let mut 書き換え = 当て先の書き換え::from層list(またいだ鏡像の層list);
        let 操作list = self.操作list().iter().map(|操作| match 操作 {
            箱の中の操作::選ぶ(選択) => 箱の中の操作::選ぶ(match 選択 {
                選んだ要素::頂点(集合) => 選んだ要素::頂点(集合.iter().map(|元| 書き換え.頂点(元)).collect()),
                選んだ要素::辺(集合) => 選んだ要素::辺(集合.iter().map(|元| 書き換え.辺(元)).collect()),
                選んだ要素::面(集合) => 選んだ要素::面(集合.iter().map(|元| 書き換え.面(元)).collect()),
            }),
            他 => 他.clone(),
        }).collect();
        Self::from操作list(操作list)
    }
}
