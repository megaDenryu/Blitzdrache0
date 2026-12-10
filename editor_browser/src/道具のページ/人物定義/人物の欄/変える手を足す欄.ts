import { div, DivC, SelectC, TextAreaC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 変える手の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 操作の行のクラス, 新しい中身の欄のクラス, 説明のクラス, 選択欄のクラス } from './style.css.ts'
import { 変える手の種類List, 変える手の説明 } from './変える手の種類.ts'

// 変える手を足す欄とは、まだ使っていない手を選び、中身を書いてから、変える手を足す欄のことである。使った手は選べない(同じ手を2回書けないため)。
// 核は空の中身を断るため、足す前に中身を書かせる。選んだ手と書いた中身は、ページの状態の書きかけが持つ(配置が作り直されても残すため)。
// 書きかけは、変える手を足す操作が適用されたときに空へ戻る。断られたり送れなかったりしたときは、打った文を残す。
// 動機が無いとき(動機の核を書いていないとき)は、変える手を足せない。
export class 変える手を足す欄 extends DivC {
    private 選べる手の今 = ''
    private readonly 案内 = div({ class: 説明のクラス })
    private readonly 選んだ手の説明 = div({ class: 説明のクラス })
    private readonly 手の選択欄: SelectC
    private readonly 中身の欄: TextAreaC
    private readonly 足すボタン: 押せるボタン

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 操作の行のクラス })
        this.手の選択欄 = new SelectC({ class: 選択欄のクラス })
        this.中身の欄 = new TextAreaC({ class: 新しい中身の欄のクラス, rows: 2, placeholder: '足す手の中身(空にできない)', spellcheck: false })
        this.足すボタン = new 押せるボタン('変える手を足す').onClick(() => this.足す())
        this.手の選択欄.onSelectChange(() => this.手を選んだ())
        this.中身の欄.onInput(() => this.状態.足す欄の書きかけ.変える手の中身を置く(this.中身の欄.getValue()))
        this.childs([this.案内, this.手の選択欄, this.選んだ手の説明, this.中身の欄, this.足すボタン])
    }

    映す(使った手List: readonly 変える手の素データKind[], 動機があるか: boolean): void {
        const 選べる手List = 変える手の種類List.filter((手) => !使った手List.includes(手))
        this.選択肢を映す(選べる手List)
        this.書きかけへ合わせる(選べる手List)
        const 使える = 動機があるか && 選べる手List.length > 0
        this.手の選択欄.setDisabled(!使える)
        this.中身の欄.setDisabled(!使える)
        this.足すボタン.使えるかを設定する(使える)
        this.案内.setTextContent(動機があるか ? (選べる手List.length === 0 ? '3つの手を全部使っている' : '') : '動機の核を書くと、変える手を足せる')
    }

    // 選べる手が変わったときだけ、選択肢を作り直す(開いている選択肢を、映し直しで壊さないため)。
    private 選択肢を映す(選べる手List: readonly 変える手の素データKind[]): void {
        const 指紋 = JSON.stringify(選べる手List)
        if (指紋 === this.選べる手の今) return
        this.選べる手の今 = 指紋
        this.手の選択欄.setOptions(選べる手List.map((手) => ({ value: 手, text: 手 })))
    }

    // 書きかけの手(選べるときだけ)と中身を、欄へ映す。同じときは書き戻さない(入力中の欄のキャレットを飛ばさないため)。
    private 書きかけへ合わせる(選べる手List: readonly 変える手の素データKind[]): void {
        const 書きかけ = this.状態.足す欄の書きかけ.変える手()
        const 選んだ手 = 選べる手List.find((手) => 手 === 書きかけ.手)
        if (選んだ手 !== undefined && this.手の選択欄.getValue() !== 選んだ手) this.手の選択欄.setValue(選んだ手)
        if (this.中身の欄.getValue() !== 書きかけ.中身) this.中身の欄.setValue(書きかけ.中身)
        this.選んだ手の説明を映す()
    }

    private 手を選んだ(): void {
        this.状態.足す欄の書きかけ.変える手の手を置く(this.手の選択欄.getValue())
        this.選んだ手の説明を映す()
    }

    // 選んでいる手が何をする手かを、説明書の文で添える。
    private 選んだ手の説明を映す(): void {
        const 手 = 変える手の種類List.find((種類) => 種類 === this.手の選択欄.getValue())
        this.選んだ手の説明.setTextContent(手 === undefined ? '' : 変える手の説明[手])
    }

    private 足す(): void {
        const 手 = 変える手の種類List.find((種類) => 種類 === this.手の選択欄.getValue())
        const 中身 = this.中身の欄.getValue()
        if (手 === undefined || 中身.trim() === '') return
        this.状態.操作を渡す({ 領域: '動機', 種類: '変える手を足す', 手, 中身 })
    }
}
