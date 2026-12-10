import type { 人物定義の道具のコマンドの素データ } from '../../../生成/人物定義.ts'
import type { コマンド送信の結果 } from '../../../シェル/道具のページの契約/index.ts'
import { type 文字の欄の宛先, 位置がずれるか, 位置で指すか, 適用後に選ぶ場面, 文を変えるコマンド, 文を判定する, type 送る要求 } from '../操作/index.ts'
import type { 下書き帳 } from './下書き帳.ts'
import type { 位置がずれた回数 } from './位置がずれた回数.ts'
import type { 映した内容と窓口, 送り先 } from './映した内容と窓口.ts'
import type { 送信結果の反映 } from './送信結果の反映.ts'
import type { 見せ方の状態 } from './見せ方の状態.ts'

// 人物定義の送り手とは、最後に映した素データと、送信の列を持ち、利用者の1つの操作ごとに、送る直前に、最後に映した素データと下書きからコマンド1つを作って直列に送るもののことである。
// 送るのは、配置が生きていて窓口が結ばれている間だけである。配置が無い間は、列を止めて待つ。
// 送る基準は、シェルが、このページが最後に映した素データの基準にそろえる。窓口は、シェルが結果を映し終えてから「適用した」を返すため、次の操作は前の操作の結果へ当たる。
// 位置で指す操作は、受けたときより位置がずれた回数が増えていれば、別の対象へ当たるおそれがあるため、送らずに捨てて知らせる。
// 送った結果が適用したでなければ、文字の欄の確定は未送信の下書きとして残し、文字の欄でない操作は捨てる。どちらも自動では送り直さず、購読者へ知らせて映し直させる。
export class 人物定義の送り手 {
    private 動いているか = false
    private readonly 待ち: 送る要求[] = []

    constructor(
        private readonly 映し: 映した内容と窓口,
        private readonly 下書き帳: 下書き帳,
        private readonly 見せ方: 見せ方の状態,
        private readonly ずれ: 位置がずれた回数,
        private readonly 反映: 送信結果の反映,
        private readonly 変化の知らせ先: () => void,
    ) {}

    // 送信が動いているか、列に待っている要求がある間は真である。
    送信中か(): boolean {
        return this.動いているか || this.待ち.length > 0
    }

    // 素データが映ったとき、止まっていた列を進める。
    再開する(): void {
        void this.排出する()
    }

    積む(要求: 送る要求): void {
        this.待ち.push(要求)
        this.変化の知らせ先()
        void this.排出する()
    }

    private async 排出する(): Promise<void> {
        if (this.動いているか) return
        this.動いているか = true
        let 処理した = false
        try {
            for (let 先 = this.映し.送り先を探す(); 先 !== undefined && this.待ち.length > 0; 先 = this.映し.送り先を探す()) {
                const 要求 = this.待ち.shift()
                if (要求 === undefined) continue
                処理した = true
                await this.要求を1つ処理する(要求, 先)
            }
        } finally {
            this.動いているか = false
            if (処理した) this.変化の知らせ先()
        }
    }

    // 処理が投げても、列を止めない。列に残る後続の要求を送れなくするより、投げた要求1つを捨てて、誤りを見えるところへ出す。
    private async 要求を1つ処理する(要求: 送る要求, 先: 送り先): Promise<void> {
        try {
            if (要求.種類 === '文字の欄の確定') await this.文字の欄を送る(要求.宛先, 要求.文, 先)
            else await this.操作を送る(要求.コマンド, 要求.受けたときの位置がずれた回数, 先)
        } catch (誤り) {
            console.error('人物定義の要求を送れなかった', 誤り)
        }
        this.変化の知らせ先()
    }

    private async 文字の欄を送る(宛先: 文字の欄の宛先, 文: string, 先: 送り先): Promise<void> {
        const 下書き = this.下書き帳.探す(宛先)
        if (下書き === undefined) return
        switch (文を判定する(宛先, 文, 下書き.コピー, 先.素データ)) {
            case '素データと同じ':
                this.反映.文が素データへ入った(宛先, 文)
                return
            case '食い違った':
                this.反映.食い違った(宛先)
                return
            case '送る':
                await this.変えるコマンドを送る(宛先, 文, 先)
        }
    }

    private async 変えるコマンドを送る(宛先: 文字の欄の宛先, 文: string, 先: 送り先): Promise<void> {
        const コマンド = 文を変えるコマンド(先.素データ, 宛先, 文)
        if (コマンド === undefined) {
            this.反映.食い違った(宛先)
            return
        }
        const 結果 = await 先.窓口.コマンドの列を送る([コマンド])
        if (結果.種類 === '適用した') {
            this.反映.文が素データへ入った(宛先, 文)
            return
        }
        this.反映.文が適用されなかった(宛先)
        this.結果から位置のずれを見る(結果)
    }

    private async 操作を送る(コマンド: 人物定義の道具のコマンドの素データ, 受けた回数: number, 先: 送り先): Promise<void> {
        if (位置で指すか(コマンド) && 受けた回数 < this.ずれ.今()) {
            this.反映.操作を送らなかった()
            return
        }
        const 選ぶ場面 = 適用後に選ぶ場面(コマンド, this.見せ方.場面の番号(), 先.素データ.場面list.length)
        const 結果 = await 先.窓口.コマンドの列を送る([コマンド])
        if (結果.種類 !== '適用した') {
            this.結果から位置のずれを見る(結果)
            return
        }
        if (位置がずれるか(コマンド)) this.ずれ.増やす()
        this.反映.操作が適用された(コマンド, 選ぶ場面)
    }

    // 基準が古くて断られたか結果が分からないときは、素データが変わっているかもしれないため、位置がずれたものとして扱う。
    // 切れていて送れなかったか、ほかの失敗のときは、何も変わっていない。
    private 結果から位置のずれを見る(結果: コマンド送信の結果): void {
        if (結果.種類 === '基準が古くて断られた' || 結果.種類 === '結果が分からない') this.ずれ.増やす()
    }
}
