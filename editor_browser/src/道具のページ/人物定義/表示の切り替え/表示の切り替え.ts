import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義のページの状態, 表示 } from '../ページの状態/index.ts'
import { 表示のボタンのクラス, 表示の切り替えのクラス, 表示の選択の属性 } from './style.css.ts'

// 表示の切り替えとは、エディタ領域に出す内容を「人物」と「会話」から選ぶボタンの組のことである。選んでいる表示は、ページの状態が持つ。
export class 表示の切り替え extends DivC {
    private readonly 人物のボタン: 押せるボタン
    private readonly 会話のボタン: 押せるボタン

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 表示の切り替えのクラス })
        this.人物のボタン = new 押せるボタン('人物').addClass(表示のボタンのクラス).onClick(() => 状態.表示を切り替える('人物'))
        this.会話のボタン = new 押せるボタン('会話').addClass(表示のボタンのクラス).onClick(() => 状態.表示を切り替える('会話'))
        this.childs([this.人物のボタン, this.会話のボタン])
    }

    映す(): void {
        this.選択を映す(this.人物のボタン, '人物')
        this.選択を映す(this.会話のボタン, '会話')
    }

    private 選択を映す(ボタン: 押せるボタン, 表示: 表示): void {
        ボタン.toggleAttribute(表示の選択の属性.attribute, this.状態.表示() === 表示, 表示の選択の属性.value.選択中)
    }
}
