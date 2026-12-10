import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 場面の行 } from './場面の行.ts'
import { 行の列のクラス } from './style.css.ts'
import { 覆うマスの数 } from './覆うマスの数.ts'

// 場面の行の列とは、場面を番号の順に縦へ並べた場面の行の列のことである。映し直すときは、行の数を末尾で合わせ、中身だけを書き換える。
export class 場面の行の列 extends DivC {
    private readonly 行List: 場面の行[] = []

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 行の列のクラス })
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        while (this.行List.length < 素データ.場面list.length) this.行を足す()
        while (this.行List.length > 素データ.場面list.length) this.行List.pop()?.delete()
        const 選んでいる番号 = this.状態.選んでいる場面()?.番号
        素データ.場面list.forEach((場面, 番号) => this.行List[番号].映す(番号, 場面, 番号 === 選んでいる番号, 覆うマスの数(素データ.進行の表, 番号)))
    }

    private 行を足す(): void {
        const 番号 = this.行List.length
        const 行 = new 場面の行(() => this.状態.場面を選ぶ(番号))
        this.行List.push(行)
        this.child(行)
    }
}
