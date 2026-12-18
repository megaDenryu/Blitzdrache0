//! @explain 参照先の宣言に対して利用者が置いた値は、そのインスタンスが持つ。
use crate::{アセットの識別子, ゲームオブジェクトの名前, ローカル変換, 公開パラメータの値, 公開パラメータの値の表, 公開パラメータの識別子};

/// @proof プレハブのインスタンスとは、別のプレハブを自分のローカル変換で配置する、子を持てないゲームオブジェクトのことであり、名前・ローカル変換・参照先・公開パラメータの値の表を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct プレハブのインスタンス {
    名前: ゲームオブジェクトの名前,
    ローカル変換: ローカル変換,
    参照先: アセットの識別子,
    値: 公開パラメータの値の表,
}
impl プレハブのインスタンス {
    /// @explain 配置と、参照先に対する値から作る。
    pub fn new(名前: ゲームオブジェクトの名前, ローカル変換: ローカル変換, 参照先: アセットの識別子, 値: 公開パラメータの値の表) -> Self {
        Self { 名前, ローカル変換, 参照先, 値 }
    }
    /// @explain 一覧での表示名。
    pub fn 名前(&self) -> &ゲームオブジェクトの名前 {
        &self.名前
    }
    /// @explain 親の空間でのローカル変換。
    pub fn ローカル変換(&self) -> ローカル変換 {
        self.ローカル変換
    }
    /// @explain @contract このインスタンスの宣言元(値の表の識別子を出したプレハブ)のアセットの識別子。差し込み口の値があれば、実際に置くプレハブはそちらである。
    pub fn 参照先(&self) -> アセットの識別子 {
        self.参照先
    }
    /// @explain 利用者が明示的に置いた値。
    pub fn 公開パラメータの値の表(&self) -> &公開パラメータの値の表 {
        &self.値
    }
    #[must_use]
    pub(crate) fn with公開パラメータの値(&self, 識別子: 公開パラメータの識別子, 値: Option<公開パラメータの値>) -> Self {
        let mut 後 = self.clone();
        match 値 {
            Some(値) => {
                後.値.insert(識別子, 値);
            }
            None => {
                後.値.remove(&識別子);
            }
        }
        後
    }
    // @contract @explain 参照先と値の表を一緒に置き換えた値。値の表の識別子は参照先が発行した番号なので、片方だけを替える口は持たない。
    #[must_use]
    pub(crate) fn with参照先と値(&self, 参照先: アセットの識別子, 値: 公開パラメータの値の表) -> Self {
        Self {
            名前: self.名前.clone(),
            ローカル変換: self.ローカル変換,
            参照先,
            値,
        }
    }
    #[must_use]
    pub(crate) fn with名前(&self, 名前: ゲームオブジェクトの名前) -> Self {
        Self { 名前, ..self.clone() }
    }
    #[must_use]
    pub(crate) fn withローカル変換(&self, ローカル変換: ローカル変換) -> Self {
        Self { ローカル変換, ..self.clone() }
    }
    /// @explain 参照先と、使われていない値も含む差し替え先。
    pub fn iter参照先(&self) -> impl Iterator<Item = アセットの識別子> + '_ {
        std::iter::once(self.参照先).chain(self.値.values().filter_map(公開パラメータの値::プレハブの参照先))
    }
}
impl blitz_design::M不変Data for プレハブのインスタンス {}
impl blitz_design::MValueObject for プレハブのインスタンス {}
