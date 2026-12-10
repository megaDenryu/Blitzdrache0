import { div, DivC, SelectC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物の一覧の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 操作の行のクラス, 説明のクラス, 選択欄のクラス } from './style.css.ts'

const 相手を選ぶ前の値 = ''

// つながりの相手を足す欄とは、人物の一覧から相手を選び、つながりの末尾へ足す欄のことである。
// 人物の一覧は、人物のフォルダーを読んだ結果であり、読めなかったファイルの件数も出す(一覧に出ない人物がいることを、利用者が分かるようにするため)。
// 選択肢は、人物の一覧が変わったときだけ作り直す(開いている選択肢と選んでいる値を、映し直しで壊さないため)。足した相手が素データに入って、つながりの数が変わったら、選び直す前の状態へ戻す。
export class つながりの相手を足す欄 extends DivC {
    private 人物の一覧の今 = ''
    private つながりの数の今 = 0
    private readonly 案内 = div({ class: 説明のクラス })
    private readonly 選択欄: SelectC
    private readonly 足すボタン: 押せるボタン

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 操作の行のクラス })
        this.選択欄 = new SelectC({ class: 選択欄のクラス })
        this.足すボタン = new 押せるボタン('相手を足す').onClick(() => this.足す())
        this.childs([this.選択欄, this.足すボタン, this.案内])
    }

    映す(一覧: 人物の一覧の表示用の素データ, つながりの数: number): void {
        this.選択肢を映す(一覧)
        if (つながりの数 !== this.つながりの数の今) this.選択欄.setValue(相手を選ぶ前の値)
        this.つながりの数の今 = つながりの数
        this.足すボタン.使えるかを設定する(一覧.人物list.length > 0)
        this.案内.setTextContent(一覧.読めなかった件数 > 0 ? `読めなかった人物のファイルが${一覧.読めなかった件数}件ある(一覧に出ない)` : '')
    }

    private 選択肢を映す(一覧: 人物の一覧の表示用の素データ): void {
        const 指紋 = JSON.stringify(一覧.人物list)
        if (指紋 === this.人物の一覧の今) return
        this.人物の一覧の今 = 指紋
        const 前の値 = this.選択欄.getValue()
        this.選択欄.setOptions([
            { value: 相手を選ぶ前の値, text: '(相手を選ぶ)' },
            ...一覧.人物list.map((人物) => ({ value: 人物.識別子, text: `${人物.名前}(${人物.ファイル})` })),
        ])
        if (一覧.人物list.some((人物) => 人物.識別子 === 前の値)) this.選択欄.setValue(前の値)
    }

    private 足す(): void {
        const 相手 = this.選択欄.getValue()
        const 素データ = this.状態.映した素データ()
        if (相手 === 相手を選ぶ前の値 || 素データ === undefined) return
        this.状態.操作を渡す({ 領域: 'つながり', 種類: '相手を足す', 位置: 素データ.つながりlist.length, 相手, 名前の控え: null, 関係: null })
    }
}
