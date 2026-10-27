import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import { 数の項目 } from './数の項目.ts'
import { 数の一覧のクラス } from './style.css.ts'

export interface I数の一覧配線 {
    on選ぶ(位置: number): void
}

// 数の一覧とは、数の並びの項目を位置の順に縦へ並べた部品のことである。映し直すときは、項目の数を合わせて中身だけを書き換え、押している途中の項目を作り直さない。
export class 数の一覧 extends LV2HtmlComponentBase implements I配線可能<I数の一覧配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I数の一覧配線>('数の一覧')
    private readonly _項目List: 数の項目[] = []

    constructor() {
        super()
        this._componentRoot = div({ class: 数の一覧のクラス })
    }

    配線する(配線: I数の一覧配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(数List: readonly number[], 選んでいる位置: number | null): void {
        while (this._項目List.length < 数List.length) {
            const 位置 = this._項目List.length
            const 項目 = new 数の項目().onClick(() => this._配線.先.on選ぶ(位置))
            this._項目List.push(項目)
            this._componentRoot.child(項目)
        }
        while (this._項目List.length > 数List.length) {
            this._項目List.pop()?.delete()
        }
        数List.forEach((値, 位置) => this._項目List[位置].映す(位置, 値, 位置 === 選んでいる位置))
    }
}
