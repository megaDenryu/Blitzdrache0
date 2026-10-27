import { TrC, td } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { セルの欄 } from '../文字の欄/セルの欄.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { セルを作る, type 行のセル } from './セルを作る.ts'
import type { セルの種類 } from './セルの種類.ts'
import { データセルのクラス, データ削除列のクラス } from './style.css.ts'

// 表の行とは、データの表の1行のことである。行の位置は作ったときから変わらず(行は末尾へ足し、末尾から消す)、セルは表の構造が変わるまで作り直さない。
// 削除のボタンは、指で押せる高さを持つ(マウスの重なりだけで出る操作にしない)。
export class 表の行 extends TrC {
    private readonly セルList: readonly 行のセル[]
    private 位置: バリアントの位置 | undefined

    constructor(
        状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
        private readonly 行位置: number,
        種類List: readonly セルの種類[],
    ) {
        super()
        this.セルList = 種類List.map((種類) => セルを作る(種類, 状態, 操作))
        this.childs([
            ...this.セルList.map((セル) => td({ class: データセルのクラス }).child(セル)),
            td({ class: データ削除列のクラス }).child(new 押せるボタン('×').onClick(() => this.削除する()).setTooltip('この行を削除')),
        ])
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ, 文書: 仕様データの素データ): void {
        this.位置 = 位置
        this.セルList.forEach((セル, 列位置) => {
            const キー = バリアント.columns[列位置].key
            セル.映す(new セルの欄(位置.シート識別子, 位置.バリアント位置, this.行位置, キー), 文書)
        })
    }

    private 削除する(): void {
        if (this.位置 !== undefined) this.操作.行を削除する(this.位置, this.行位置)
    }
}
