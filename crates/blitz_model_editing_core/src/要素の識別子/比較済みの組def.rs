//! @explain 比較済みの組: 由来の比較の中で、すでに比べ始めた由来の組の一覧。

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::元の要素;

// @explain @contract 配列に覚える組の上限。比べ始める組の数は、たどる元の要素の階層の数と要素数で決まり、鏡・押し出し・面取りを数回重ねた普通のモデルの識別子ではこの数に収まる。
const 配列に覚える組の上限: usize = 16;

// @explain 一方の由来の番地と他方の由来の番地の組。
type 番地の組 = (usize, usize);

/// @explain @purpose @contract @rejected 比較済みの組とは、1回の由来の比較の中で、すでに比べ始めた由来の組(一方の由来の番地と他方の由来の番地の組)を覚える値のことである。
/// 由来は `Arc` で共有されて入れ子になるので、共有を木として展開して比べると、手間が入れ子の階層の数の指数になる。比べ始めた組を覚え、同じ組は2回目から飛ばす。
/// 比較は違いが1つ見つかった時点で全体が終わるので、覚えた組が再び現れるのは、その組が等しいときだけである。覚えた組は、比較の間だけ借りている由来を指し、比較が終わると破棄する。
/// 識別子の比較は並べ替えと表の探索で何度も呼ばれるので、組は16組までは配列に覚え、超えたときだけ HashSet をヒープに確保して移す。HashSet を持った後は配列を読まない(`初めて比べる組か` の中だけで守る)。組を覚えるのは、元の要素の列を両方とも持つ由来の組をたどるときだけである。
/// 2つの持ち方を列挙の選択肢に分けないのは、配列の選択肢だけが大きく、列挙型全体の大きさが配列の大きさに引き上げられるためである(配列を Box に入れると、ヒープ確保を避ける目的が失われる)。
pub(super) struct 比較済みの組 {
    組list: [番地の組; 配列に覚える組の上限], // 先頭から self.数 個だけが覚えた組。溢れた後は読まない
    数: usize,
    溢れた組set: Option<HashSet<番地の組>>, // 配列に収まらなくなった後の組。配列の組も移してある
}

impl Default for 比較済みの組 {
    fn default() -> Self {
        Self {
            組list: [(0, 0); 配列に覚える組の上限],
            数: 0,
            溢れた組set: None,
        }
    }
}

impl 比較済みの組 {
    /// @explain @purpose 一方の由来の元の要素の列と、他方の由来の元の要素の列を比べる。どちらかの列が空なら、たどる入れ子が無いので、組を覚えずに長さで決める。
    /// 両方に要素があれば、その由来の組を初めて比べるときだけ先頭から比べ、すでに比べ始めた組は等しいとする。
    pub(super) fn 元の要素listを比べる<由来>(&mut self, 一方の由来: &由来, 一方: &[元の要素], 他方の由来: &由来, 他方: &[元の要素]) -> Ordering {
        if 一方.is_empty() || 他方.is_empty() {
            return 一方.len().cmp(&他方.len());
        }
        if !self.初めて比べる組か(一方の由来, 他方の由来) {
            return Ordering::Equal;
        }
        元の要素::listを比較(一方, 他方, self)
    }

    // @explain 一方の由来と他方の由来の組を、初めて比べるかを答える。初めてなら、組を覚える。配列が埋まっていれば、配列の組とこの組を HashSet へ移す。
    fn 初めて比べる組か<由来>(&mut self, 一方: &由来, 他方: &由来) -> bool {
        let 組 = (std::ptr::from_ref(一方).addr(), std::ptr::from_ref(他方).addr());
        if let Some(組set) = &mut self.溢れた組set {
            return 組set.insert(組);
        }
        let (覚えた組list, 空いている組list) = self.組list.split_at_mut(self.数);
        if 覚えた組list.contains(&組) {
            return false;
        }
        match 空いている組list.first_mut() {
            Some(空き) => {
                *空き = 組;
                self.数 += 1;
            }
            None => {
                self.溢れた組set = Some(覚えた組list.iter().copied().chain([組]).collect());
            }
        }
        true
    }
}
