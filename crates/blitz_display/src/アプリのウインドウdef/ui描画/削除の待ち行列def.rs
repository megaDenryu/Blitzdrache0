//! @purpose @explain @external 鏡像から外した画像のうち、まだ削除の更新にしていないものの識別子を、次回の反映まで預かる。egui の契約では、解放はその実行のメッシュを描いた後に反映するためである。

use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;

pub(super) struct 削除の待ち行列 {
    識別子list: Vec<描画用のテクスチャ識別子>,
}

impl 削除の待ち行列 {
    pub(super) fn new() -> Self {
        Self { 識別子list: Vec::new() }
    }

    pub(super) fn 識別子を預ける(&mut self, 識別子: 描画用のテクスチャ識別子) {
        self.識別子list.push(識別子);
    }

    // @explain 預かっている識別子を渡し、待ち行列を空にする。領域を確保し直さず、預かった識別子が無いときはメモリを確保しない。
    pub(super) fn take識別子list(&mut self) -> Vec<描画用のテクスチャ識別子> {
        std::mem::take(&mut self.識別子list)
    }

    // @explain @contract 取り出した識別子を、取り出した後に預かった識別子の前へ戻す。削除の更新を出せなかったときに、次回の反映が出し直せるようにする。
    pub(super) fn 識別子listを先頭へ戻す(&mut self, mut 識別子list: Vec<描画用のテクスチャ識別子>) {
        識別子list.append(&mut self.識別子list);
        self.識別子list = 識別子list;
    }
}
