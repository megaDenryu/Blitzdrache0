import { TrC, td, type TdC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様バリアント素データ } from '../../../生成/仕様編集.ts'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { セルの欄 } from '../文字の欄/セルの欄.ts'
import type { バリアントの位置 } from '../操作/バリアントの位置.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { セルを作る, type 行のセル } from './セルを作る.ts'
import { type セルの種類, セルの種類が等しいか } from './セルの種類.ts'
import { データセルのクラス, データ削除列のクラス } from './style.css.ts'

// 表の行とは、データの表の1行のことである。行の位置は作ったときから変わらず(行は末尾へ足し、末尾から消す)、セルは、その列のセルの種類が変わるまで作り直さない。
// 削除のボタンは、指で押せる高さを持つ(マウスの重なりだけで出る操作にしない)。
export class 表の行 extends TrC {
    private readonly セルList: 行のセル[] = []
    private readonly 枠List: TdC[] = []
    private readonly 削除の枠: TdC
    private 位置: バリアントの位置 | undefined

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
        private readonly 行位置: number,
        種類List: readonly セルの種類[],
    ) {
        super()
        this.削除の枠 = td({ class: データ削除列のクラス }).child(new 押せるボタン('×').onClick(() => this.削除する()).setTooltip('この行を削除'))
        this.child(this.削除の枠)
        this.種類を合わせる([], 種類List)
    }

    // 列ごとにセルの種類を比べ、種類が変わった列のセルだけを作り直す。列が増えたら末尾へ足し、減ったら末尾から消す(入力中のセルのフォーカスを、ほかの列のために壊さないため)。
    種類を合わせる(前の種類List: readonly セルの種類[], 新しい種類List: readonly セルの種類[]): void {
        新しい種類List.forEach((種類, 列位置) => {
            if (列位置 < this.セルList.length && セルの種類が等しいか(前の種類List[列位置], 種類)) return
            const セル = セルを作る(種類, this.状態, this.操作)
            if (列位置 < this.セルList.length) {
                this.枠List[列位置].clearChildren().child(セル)
                this.セルList[列位置] = セル
                return
            }
            const 枠 = td({ class: データセルのクラス }).child(セル)
            this.insertChildAt(列位置, 枠)
            this.枠List.push(枠)
            this.セルList.push(セル)
        })
        while (this.セルList.length > 新しい種類List.length) {
            this.セルList.pop()
            this.枠List.pop()?.delete()
        }
    }

    映す(位置: バリアントの位置, バリアント: 仕様バリアント素データ, ファイル: 仕様データの素データ): void {
        this.位置 = 位置
        this.セルList.forEach((セル, 列位置) => {
            const キー = バリアント.columns[列位置].key
            セル.映す(new セルの欄(位置.シート識別子, 位置.バリアント位置, this.行位置, キー), ファイル)
        })
    }

    private 削除する(): void {
        if (this.位置 !== undefined) this.操作.行を削除する(this.位置, this.行位置)
    }
}
