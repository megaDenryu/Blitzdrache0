import type { 仕様シート } from '../仕様シート.ts'
import { CSharp型定義を生成する } from './CSharp生成.ts'
import { Python型定義を生成する } from './Python生成.ts'
import { Rust型定義を生成する } from './Rust生成.ts'
import { TypeScript型定義を生成する } from './TypeScript生成.ts'

export { 仕様JSONを生成する } from './JSON生成.ts'

export type コード生成の言語 = 'ts' | 'rust' | 'csharp' | 'python'

export const コード生成の言語一覧: readonly コード生成の言語[] = ['ts', 'rust', 'csharp', 'python']

const 既定の共用体名 = 'UnionSpec'

// 言語ごとの型定義とクライアントコードを生成する。
// switchで全分岐を書き切ることで、言語を足したときに
// ここが型検査で落ちる。既定の分岐へ黙って吸い込ませない。
export function 型定義コードを生成する(シート: 仕様シート, 言語: コード生成の言語): string {
    const 共用体名 = シート.共用体名 || 既定の共用体名
    switch (言語) {
        case 'ts':
            return TypeScript型定義を生成する(シート, 共用体名)
        case 'rust':
            return Rust型定義を生成する(シート, 共用体名)
        case 'csharp':
            return CSharp型定義を生成する(シート, 共用体名)
        case 'python':
            return Python型定義を生成する(シート, 共用体名)
    }
}
