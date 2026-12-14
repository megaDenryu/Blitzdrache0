import type { 仕様データの素データ, 値オブジェクト素データ } from '../../../生成/仕様編集.ts'
import { 素データの操作へ包む } from '../編集モデル/コマンド/ファイルコマンド.ts'
import { 値オブジェクトを変更するコマンド } from '../編集モデル/コマンド/値オブジェクトを変更するコマンド.ts'
import type { 値オブジェクト差分 } from '../編集モデル/値オブジェクト定義.ts'
import type { 消した要素 } from '../ページの状態/消した要素.ts'
import { シートを探す } from './シートを探す.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 選択肢に分ける } from './選択肢に分ける.ts'

export type 値オブジェクトの項目 = '名前' | '選択肢'

// 値オブジェクトの欄とは、シートの値オブジェクト1つの項目(名前・列挙の選択肢)1つの欄の指定である。
// 変更先の行は、その値オブジェクト1つの素データである。位置と下書きの行のコピーで指す。
export class 値オブジェクトの欄 implements 欄の指定 {
    readonly 鍵: string
    readonly 呼び名: string

    constructor(
        private readonly シート識別子: string,
        private readonly 位置: number,
        private readonly 項目: 値オブジェクトの項目,
    ) {
        this.鍵 = `${シート識別子}/値オブジェクト/${位置}/${項目}`
        this.呼び名 = `値オブジェクトの${項目}`
    }

    行を読む(ファイル: 仕様データの素データ): 値オブジェクト素データ | undefined {
        return シートを探す(ファイル, this.シート識別子)?.valueObjects[this.位置]
    }

    値を読む(ファイル: 仕様データの素データ): string {
        const 値オブジェクト = this.行を読む(ファイル)
        if (値オブジェクト === undefined) return ''
        switch (this.項目) {
            case '名前':
                return 値オブジェクト.name
            case '選択肢':
                return (値オブジェクト.options ?? []).join(',')
        }
    }

    位置が動くか(消した: 消した要素): boolean {
        return 消した.種類 === '値オブジェクト' && 消した.シート識別子 === this.シート識別子 && 消した.位置 <= this.位置
    }

    文を当てる(ファイル: 仕様データの素データ, 文: string): 仕様データの素データ {
        return 素データの操作へ包む(new 値オブジェクトを変更するコマンド(this.シート識別子, this.位置, this.差分(文)))(ファイル)
    }

    private 差分(文: string): 値オブジェクト差分 {
        switch (this.項目) {
            case '名前':
                return { 名前: 文 }
            case '選択肢':
                return { 列挙選択肢: 選択肢に分ける(文) }
        }
    }
}
