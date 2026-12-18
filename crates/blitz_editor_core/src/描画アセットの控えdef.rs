//! @explain @contract @purpose 描画のために保存先から読んだアセットの控え。履歴、書き手、編集ファイルの番号は作らない。
//! 失敗は開く操作と分ける。予告の失敗で利用者の編集を拒んではならない。
//! 捨てるのは、書けた保存先・閉じたファイル・表から消えたアセットと、それを参照する控えだけである。全部を捨てるのは、表を全部読み直したときと識別子を振り直したときだけにする。保存や関係の無いファイルを閉じるたびに、置いたインスタンスの見た目を全部読み直さないためである。
//! 控えの中身を読み書きするのはこの型のメソッドだけであり、捨てる入口は `アセットの識別子で開く窓口` の1つのメソッドである。

#[path = "描画アセットの控えdef/描画アセットの版def.rs"]
mod 描画アセットの版def;
#[path = "描画アセットの控えdef/読んだアセットdef.rs"]
mod 読んだアセットdef;

use std::collections::{BTreeMap, BTreeSet};

use crate::{アセットの識別子, アセットの識別子で開くError};
pub use 描画アセットの版def::{描画の控えの変更番号, 描画の控えの版, 描画アセットの版};
pub(crate) use 読んだアセットdef::読んだアセット;

/// @explain 描画の控えの直しとは、描画アセットの控えから捨てるものの指定のことである。
pub(crate) enum 描画の控えの直し {
    全部捨てる,
    捨てる(BTreeSet<アセットの識別子>), // 挙げたアセットと、それを参照する控えと、読めなかった結果。読めなかった結果は、表を読み直したときに開けなかった理由を消すのと同じく、次に読むときにやり直す
}

// @explain 控えた結果とは、1つのアセットを読んだ結果と、記録した時点の変更番号の組のことである。
struct 控えた結果 {
    変更番号: 描画の控えの変更番号,
    結果: Result<読んだアセット, アセットの識別子で開くError>,
}

/// @explain 描画アセットの控えとは、描画のために保存先から読んだアセットの結果を、アセットの識別子ごとに持つ控えのことである。
#[derive(Default)]
pub(crate) struct 描画アセットの控え {
    変更番号: 描画の控えの変更番号, // 最後に記録したか捨てた時点
    控えmap: BTreeMap<アセットの識別子, 控えた結果>,
}

impl 描画アセットの控え {
    pub(crate) fn 版(&self) -> 描画の控えの版 {
        描画の控えの版::from変更番号(self.変更番号)
    }

    pub(crate) fn 控えたか(&self, 識別子: アセットの識別子) -> bool {
        self.控えmap.contains_key(&識別子)
    }

    pub(crate) fn find読んだアセット(&self, 識別子: アセットの識別子) -> Option<(描画の控えの変更番号, &読んだアセット)> {
        let 控えた = self.控えmap.get(&識別子)?;
        Some((控えた.変更番号, 控えた.結果.as_ref().ok()?))
    }

    pub(crate) fn find読めなかった理由(&self, 識別子: アセットの識別子) -> Option<&アセットの識別子で開くError> {
        self.控えmap.get(&識別子)?.結果.as_ref().err()
    }

    pub(crate) fn iter読んだアセット(&self) -> impl Iterator<Item = (アセットの識別子, 描画の控えの変更番号, &読んだアセット)> {
        self.控えmap.iter().filter_map(|(&識別子, 控えた)| Some((識別子, 控えた.変更番号, 控えた.結果.as_ref().ok()?)))
    }

    pub(crate) fn iter控えた識別子(&self) -> impl Iterator<Item = アセットの識別子> + '_ {
        self.控えmap.keys().copied()
    }

    pub(crate) fn 記録する(&mut self, 識別子: アセットの識別子, 結果: Result<読んだアセット, アセットの識別子で開くError>) {
        self.変更番号 = self.変更番号.calc次の番号();
        self.控えmap.insert(識別子, 控えた結果 { 変更番号: self.変更番号, 結果 });
    }

    pub(crate) fn apply直し(&mut self, 直し: 描画の控えの直し) {
        let 前の数 = self.控えmap.len();
        match 直し {
            描画の控えの直し::全部捨てる => self.控えmap.clear(),
            描画の控えの直し::捨てる(識別子set) => {
                let 捨てるset = self.calc参照元を含めた識別子set(識別子set);
                self.控えmap.retain(|識別子, 控えた| !捨てるset.contains(識別子) && 控えた.結果.is_ok());
            }
        }
        if self.控えmap.len() != 前の数 {
            self.変更番号 = self.変更番号.calc次の番号();
        }
    }

    // @contract @explain 根は参照先がそろっていることを前提に読み直しを省くので、参照先を捨てたら、それを参照する控えも捨てる。
    fn calc参照元を含めた識別子set(&self, mut 識別子set: BTreeSet<アセットの識別子>) -> BTreeSet<アセットの識別子> {
        loop {
            let 足すlist: Vec<アセットの識別子> = self
                .iter読んだアセット()
                .filter(|(識別子, _, 読んだ)| !識別子set.contains(識別子) && !読んだ.参照先().is_disjoint(&識別子set))
                .map(|(識別子, _, _)| 識別子)
                .collect();
            if 足すlist.is_empty() {
                return 識別子set;
            }
            識別子set.extend(足すlist);
        }
    }
}
