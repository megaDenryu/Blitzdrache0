import { div, DivC, TextAreaC, TextInputC } from 'sengen-ui'
import { 入力欄のクラス, 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 会話の種類の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import type { 会話の列の内容 } from './会話の列の内容.ts'
import { 話者の候補欄 } from './話者の候補欄.ts'
import { 行を足す欄のクラス, 説明のクラス, 足す文の欄のクラス, 話者の欄の枠のクラス, 話者の行のクラス } from './style.css.ts'

// 行を足す欄とは、会話の末尾へ行を足すために、話者と文を書いて「行を足す」を押す欄のことである。
// 核は空か空白だけの話者と文を断るので、話者と文を書いてから足せる。話者の初めの値は、この人物の名前である。
// 書いた話者と文は、ページの状態の書きかけが持ち、行を足す操作が適用されるまで残す(位置がずれて送らなかったときや、断られたときや、配置が作り直されたときに、書いた文を失わないため)。
export class 行を足す欄 extends DivC {
    private 内容: 会話の列の内容 | undefined
    private readonly 話者入力 = new TextInputC({ class: 入力欄のクラス, placeholder: '話者(1行)' })
    private readonly 文入力 = new TextAreaC({ class: 足す文の欄のクラス, rows: 2, placeholder: '台詞の文。改行を含んでよい', spellcheck: false })
    private readonly 候補欄: 話者の候補欄
    private readonly 足すボタン = new 押せるボタン('行を足す')
    private readonly 注意書き = div({ class: 説明のクラス })

    constructor(
        private readonly 状態: 人物定義のページの状態,
        private readonly 会話の種類: 会話の種類の素データKind,
    ) {
        super({ class: 行を足す欄のクラス })
        this.候補欄 = new 話者の候補欄((話者) => this.話者を選んだ(話者))
        this.話者入力.onInput(() => this.話者を書いた(this.話者入力.getValue()))
        this.文入力.onInput(() => this.文を書いた())
        this.足すボタン.onClick(() => this.足す())
        this.childs([div({ class: 話者の行のクラス }).childs([div({ class: 話者の欄の枠のクラス }).child(this.話者入力), this.候補欄]), this.文入力, this.足すボタン, this.注意書き])
    }

    映す(内容: 会話の列の内容): void {
        this.内容 = 内容
        this.候補欄.映す(内容.話者の候補List)
        const 書きかけ = this.状態.足す欄の書きかけ.行(this.会話の種類)
        const 話者 = 書きかけ.話者 ?? 内容.人物の名前
        if (this.話者入力.getValue() !== 話者) this.話者入力.setValue(話者)
        if (this.文入力.getValue() !== 書きかけ.文) this.文入力.setValue(書きかけ.文)
        this.足すボタンを合わせる()
    }

    private 話者を書いた(話者: string): void {
        this.状態.足す欄の書きかけ.行の話者を置く(this.会話の種類, 話者)
        this.足すボタンを合わせる()
    }

    private 文を書いた(): void {
        this.状態.足す欄の書きかけ.行の文を置く(this.会話の種類, this.文入力.getValue())
        this.足すボタンを合わせる()
    }

    private 話者を選んだ(話者: string): void {
        this.話者入力.setValue(話者)
        this.話者を書いた(話者)
    }

    private 足せるか(): boolean {
        return this.内容 !== undefined && this.話者入力.getValue().trim() !== '' && this.文入力.getValue().trim() !== ''
    }

    private 足すボタンを合わせる(): void {
        const 場面の文 = this.内容 === undefined ? '' : `場面${this.内容.場面 + 1}の`
        this.足すボタン.setTextContent(`${場面の文}${this.会話の種類}へ行を足す`)
        this.足すボタン.使えるかを設定する(this.足せるか())
        this.注意書き.setTextContent(this.足せるか() ? '' : '話者と文を書くと足せる(空にはできない)')
    }

    private 足す(): void {
        if (this.内容 === undefined || !this.足せるか()) return
        const { 場面, 行List } = this.内容
        this.状態.操作を渡す({
            領域: '会話の行',
            種類: '会話の行を足す',
            場面,
            会話の種類: this.会話の種類,
            位置: 行List.length,
            話者: this.話者入力.getValue(),
            文: this.文入力.getValue(),
        })
    }
}
