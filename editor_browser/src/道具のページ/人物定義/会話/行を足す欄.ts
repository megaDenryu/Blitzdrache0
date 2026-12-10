import { div, DivC, TextAreaC, TextInputC } from 'sengen-ui'
import { 入力欄のクラス, 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 会話の種類の素データKind } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import type { 会話の列の内容 } from './会話の列の内容.ts'
import { 話者の候補欄 } from './話者の候補欄.ts'
import { 行を足す欄のクラス, 説明のクラス, 足す文の欄のクラス, 話者の欄の枠のクラス, 話者の行のクラス } from './style.css.ts'

// 送った足す操作とは、「行を足す」を押したときの、場面と会話の行の数のことである。送った後に同じ場面の行が増えたら足せたと分かり、欄を空にする。
interface 送った足す操作 {
    readonly 場面: number
    readonly 行の数: number
}

// 行を足す欄とは、会話の末尾へ行を足すために、話者と文を書いて「行を足す」を押す欄のことである。
// 核は空か空白だけの話者と文を断るので、話者と文を書いてから足せる。話者の初めの値は、この人物の名前である。
// 書いた話者と文は、行が足されたと素データで分かるまで残す(位置がずれて送らなかったときや、断られたときに、書いた文を失わないため)。
export class 行を足す欄 extends DivC {
    private 内容: 会話の列の内容 | undefined
    private 話者を書いたか = false
    private 送った操作: 送った足す操作 | undefined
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
        this.話者入力.onInput(() => this.書いた(true))
        this.文入力.onInput(() => this.書いた(false))
        this.足すボタン.onClick(() => this.足す())
        this.childs([div({ class: 話者の行のクラス }).childs([div({ class: 話者の欄の枠のクラス }).child(this.話者入力), this.候補欄]), this.文入力, this.足すボタン, this.注意書き])
    }

    映す(内容: 会話の列の内容): void {
        this.内容 = 内容
        this.候補欄.映す(内容.話者の候補List)
        this.足せたなら欄を空にする(内容)
        if (!this.話者を書いたか && this.話者入力.getValue() !== 内容.人物の名前) this.話者入力.setValue(内容.人物の名前)
        this.足すボタンを合わせる()
    }

    private 書いた(話者か: boolean): void {
        if (話者か) this.話者を書いたか = true
        this.足すボタンを合わせる()
    }

    private 話者を選んだ(話者: string): void {
        this.話者入力.setValue(話者)
        this.書いた(true)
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
        this.送った操作 = { 場面, 行の数: 行List.length }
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

    private 足せたなら欄を空にする(内容: 会話の列の内容): void {
        const 送った = this.送った操作
        if (送った === undefined) return
        if (送った.場面 !== 内容.場面) {
            this.送った操作 = undefined
            return
        }
        if (内容.行List.length <= 送った.行の数) return
        this.送った操作 = undefined
        this.文入力.setValue('')
        this.話者を書いたか = false
        this.話者入力.setValue(内容.人物の名前)
    }
}
