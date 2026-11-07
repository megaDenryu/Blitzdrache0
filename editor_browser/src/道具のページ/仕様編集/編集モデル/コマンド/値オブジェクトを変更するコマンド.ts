import type { 値オブジェクト差分 } from '../値オブジェクト定義.ts'
import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

// 改名に伴うカラムの型の付け替えは仕様シートが行う（値オブジェクト参照の付け替え.ts）。
export class 値オブジェクトを変更するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly 対象位置: number,
        readonly 差分: 値オブジェクト差分,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => シート.値オブジェクトを更新する(this.対象位置, this.差分))
    }
}
