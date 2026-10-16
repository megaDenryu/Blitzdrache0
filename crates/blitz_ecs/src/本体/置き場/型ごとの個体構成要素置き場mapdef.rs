//! 型ごとの個体構成要素置き場Map: 型を指定せずに扱う個体構成要素置き場の列と、型の識別から列の添字を探すmap。
//! 個体群がこの型を持ち、置き場の登録と指定した型の置き場の取り出し、および型を知らずに全置き場へ行う操作をここへ閉じる。
//!
//! 注意: 列の添字は、型を初めて登録したときに末尾へ足して以後変えない。索引がこれに依存するため、置き場を削除する操作は持たない。
//! 型を登録していない型への読みの問い合わせは、空の置き場(1件も持たない)と同じ答えになる。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断5」。

use std::any::TypeId;
use std::collections::HashMap;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;
use crate::本体::個体構成要素;
use crate::本体::置き場::個体構成要素置き場;
use crate::本体::置き場::型を指定せずに扱う個体構成要素置き場;

pub(crate) struct 型ごとの個体構成要素置き場Map {
    置き場list: Vec<Box<dyn 型を指定せずに扱う個体構成要素置き場>>,
    型から列の添字へのmap: HashMap<TypeId, usize>,
}

impl 型ごとの個体構成要素置き場Map {
    pub(crate) fn new() -> Self {
        Self {
            置き場list: Vec::new(),
            型から列の添字へのmap: HashMap::new(),
        }
    }

    /// 型T置き場を読む。登録していない型には不在を返し、呼び出し側はそれを空の置き場として扱う。
    pub(crate) fn find置き場<T: 個体構成要素>(&self) -> Option<&個体構成要素置き場<T>> {
        let 添字 = *self.型から列の添字へのmap.get(&TypeId::of::<T>())?;
        Some(to指定した型の個体構成要素置き場::<T>(self.置き場list[添字].as型の確認用の参照()))
    }

    /// 型T置き場を可変に借りる。登録していなければ、空の置き場を末尾へ足してから借りる。
    pub(crate) fn 置き場を登録して貸すmut<T: 個体構成要素>(&mut self) -> &mut 個体構成要素置き場<T> {
        let 添字 = self.登録して列の添字を得る::<T>();
        to指定した型の個体構成要素置き場mut::<T>(self.置き場list[添字].as型の確認用の参照mut())
    }

    /// 型TとU置き場を同時に可変に借りる。同じ型を2度可変に借りる要求は呼び出し側のコードの誤りであり panic で止める。
    pub(crate) fn ふたつの置き場を登録して貸すmut<T: 個体構成要素, U: 個体構成要素>(&mut self) -> (&mut 個体構成要素置き場<T>, &mut 個体構成要素置き場<U>) {
        let ひとつ目の添字 = self.登録して列の添字を得る::<T>();
        let ふたつ目の添字 = self.登録して列の添字を得る::<U>();
        let Ok([ひとつ目の個体構成要素置き場, ふたつ目の個体構成要素置き場]) = self.置き場list.get_disjoint_mut([ひとつ目の添字, ふたつ目の添字]) else {
            panic!("同じ型{}置き場を2度可変に借りようとした(ふたつの型の参照は互いに異なる型を指す)", std::any::type_name::<T>())
        };
        (
            to指定した型の個体構成要素置き場mut::<T>(ひとつ目の個体構成要素置き場.as型の確認用の参照mut()),
            to指定した型の個体構成要素置き場mut::<U>(ふたつ目の個体構成要素置き場.as型の確認用の参照mut()),
        )
    }

    /// 型の識別で置き場を型を指定せずに可変に借りる。登録していない型には不在を返す。
    pub(crate) fn find型を指定せずに扱う個体構成要素置き場mut(&mut self, 型: TypeId) -> Option<&mut dyn 型を指定せずに扱う個体構成要素置き場> {
        let 添字 = *self.型から列の添字へのmap.get(&型)?;
        Some(self.置き場list[添字].as_mut())
    }

    pub(crate) fn 個体の全個体構成要素を取り除く(&mut self, 個体: ゲーム世界の実行時個体ID) {
        for 置き場 in &mut self.置き場list {
            let _取り除けたか = 置き場.個体の値を取り除く(個体);
        }
    }

    pub(crate) fn 全部の密な列を添字の昇順へ並べ直す(&mut self) {
        for 置き場 in &mut self.置き場list {
            置き場.密な列を添字の昇順へ並べ直す();
        }
    }

    /// 登録の順で、型を指定せずに扱う個体構成要素置き場を順に返す。
    pub(crate) fn iter型を指定せずに扱う個体構成要素置き場(&self) -> impl Iterator<Item = &dyn 型を指定せずに扱う個体構成要素置き場> {
        self.置き場list.iter().map(|置き場| -> &dyn 型を指定せずに扱う個体構成要素置き場 { 置き場.as_ref() })
    }

    fn 登録して列の添字を得る<T: 個体構成要素>(&mut self) -> usize {
        if let Some(添字) = self.型から列の添字へのmap.get(&TypeId::of::<T>()) {
            return *添字;
        }
        let 添字 = self.置き場list.len();
        self.置き場list.push(Box::new(個体構成要素置き場::<T>::new()));
        self.型から列の添字へのmap.insert(TypeId::of::<T>(), 添字);
        添字
    }
}

fn to指定した型の個体構成要素置き場<T: 個体構成要素>(型の確認用の参照: &dyn std::any::Any) -> &個体構成要素置き場<T> {
    let Some(置き場) = 型の確認用の参照.downcast_ref::<個体構成要素置き場<T>>() else {
        panic!("索引が指す列の添字に型{}置き場が無い(列の添字は登録時に決まり以後変わらない)", std::any::type_name::<T>())
    };
    置き場
}

fn to指定した型の個体構成要素置き場mut<T: 個体構成要素>(型の確認用の参照: &mut dyn std::any::Any) -> &mut 個体構成要素置き場<T> {
    let Some(置き場) = 型の確認用の参照.downcast_mut::<個体構成要素置き場<T>>() else {
        panic!("索引が指す列の添字に型{}置き場が無い(列の添字は登録時に決まり以後変わらない)", std::any::type_name::<T>())
    };
    置き場
}
