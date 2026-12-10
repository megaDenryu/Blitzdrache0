import { DivC } from 'sengen-ui'
import type { つながりの相手の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 行の列のクラス } from './style.css.ts'
import { つながりの行 } from './つながりの行.ts'

// つながりの行の列とは、つながりの相手を位置の順に縦へ並べた、つながりの行の列のことである。
// 映し直すときは、行の数を末尾で合わせ、中身だけを書き換える。行は作られたときの番号の相手を映すため、行は入れ替えない(入力中の欄を壊さないため)。
export class つながりの行の列 extends DivC {
    private readonly 行List: つながりの行[] = []

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 行の列のクラス })
    }

    映す(相手List: readonly つながりの相手の表示用の素データ[]): void {
        while (this.行List.length < 相手List.length) {
            const 行 = new つながりの行(this.行List.length, this.状態)
            this.行List.push(行)
            this.child(行)
        }
        while (this.行List.length > 相手List.length) this.行List.pop()?.delete()
        相手List.forEach((相手, 位置) => this.行List[位置].映す(相手, 相手List.length))
    }
}
