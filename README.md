<h1 align="center">Rustlings Solutions</h1>
<p align="center">🗣️ · <a href="">português</a> · <a href="README.en.md">english</a>

<hr>

Minhas resoluções do projeto Rustlings, com o intuito de aprender a linguagem.

Assuntos interessantes:
- Tipagem de declarações
- Shadowing
- Retorno de funções
- `String::new` signica que `new` é uma função associada de `String`.
- Indexar uma tupla é assim: `<tupla>.<index>`. É diferente dos arrays, que são `<array>[<index>]`.
- Tentei desconstuir um array para criar um vetor com `vec![]` mas não deu certo, mas funcionou com `array.to_vec()`.
- Uma outra forma de fazer de um array um vetor, é usando map: `input.iter().map(|element| element).collect()`. Isso para a entrada/saída de: `(input: &[i32]) -> Vec<i32>`. É elegante? Infelizmente não...
- Em `fill_vec(mut vec: Vec<i32>)`, o parâmetro `vec` não precisa ser mutável na entrada. Ele se tranforma em mutável no escopo da função. 🤯 Talvez isso se dê pois fazemos uma nova declaração, passando o valor pelo borrowing, e nisso o nome possa receber a assinatura `mut` já que o novo é o nome e não o valor.