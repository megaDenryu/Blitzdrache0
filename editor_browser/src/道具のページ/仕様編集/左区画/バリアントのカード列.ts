import { DivC } from 'sengen-ui'
import type { 仕様データの素データ, 仕様シート素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { バリアントのカード } from './バリアントのカード.ts'
import { バリアントのカード列のクラス } from './style.css.ts'

// バリアントのカード列とは、選んでいるシートのバリアントのカードを位置の順に縦へ並べた部品のことである。
// カードの枚数が変わったときだけ末尾で足し引きし、既存のカードを作り直さない(中の表を作り直すと、入力の途中のセルが消えるため)。
export class バリアントのカード列 extends DivC {
    private readonly カードList: バリアントのカード[] = []

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
    ) {
        super({ class: バリアントのカード列のクラス })
    }

    映す(シート: 仕様シート素データ, ファイル: 仕様データの素データ, 横に流すか: boolean): void {
        while (this.カードList.length < シート.variants.length) {
            const カード = new バリアントのカード(this.状態, this.操作, this.カードList.length)
            this.カードList.push(カード)
            this.child(カード)
        }
        while (this.カードList.length > シート.variants.length) this.カードList.pop()?.delete()
        this.カードList.forEach((カード) => カード.映す(シート, ファイル, 横に流すか))
    }
}
