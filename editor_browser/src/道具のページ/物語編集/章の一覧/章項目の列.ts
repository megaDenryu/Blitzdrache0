import { DivC } from 'sengen-ui'
import type { 章の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 章項目 } from './章項目.ts'
import { 章項目の列のクラス } from './style.css.ts'

// 章項目の列とは、章を位置の順に縦へ並べた章項目の列のことである。映し直すときは、項目の数を末尾で合わせ、中身だけを書き換える。
export class 章項目の列 extends DivC {
    private readonly 項目List: 章項目[] = []

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 章項目の列のクラス })
    }

    映す(章List: readonly 章の表示用の素データ[], 選んでいる識別子: string | undefined): void {
        while (this.項目List.length < 章List.length) {
            const 項目 = new 章項目(this.状態)
            this.項目List.push(項目)
            this.child(項目)
        }
        while (this.項目List.length > 章List.length) this.項目List.pop()?.delete()
        章List.forEach((章, 位置) => this.項目List[位置].映す(章, 章.識別子 === 選んでいる識別子))
    }
}
