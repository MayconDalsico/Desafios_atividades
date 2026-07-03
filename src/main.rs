/*
Desafio 1
Você foi contratado como desenvolvedor júnior para o Banco Digital Futuro, uma fintech inovadora que busca 
automatizar o processamento de operações financeiras básicas. Seu primeiro desafio é criar um módulo simples 
para processar transações bancárias, garantindo que depósitos e saques sejam corretamente aplicados ao saldo 
de uma conta digital. O sistema deve receber uma operação (depositar ou sacar) e um valor, atualizar o saldo 
inicial e informar o novo saldo ou, caso o saque seja maior que o saldo disponível, exibir uma mensagem de 
erro apropriada. Este desafio é fundamental para garantir a segurança e a precisão das operações financeiras 
do banco.

Implemente um programa que leia três valores: o saldo inicial da conta (um número inteiro não negativo), 
o tipo de operação ("deposit" ou "withdraw") e o valor da operação (um número inteiro positivo). 
Se a operação for "deposit", adicione o valor ao saldo. Se for "withdraw", subtraia o valor do 
saldo apenas se houver saldo suficiente; caso contrário, exiba "Insufficient funds". Não utilize 
bibliotecas externas, apenas a biblioteca padrão da linguagem.

Entrada
Três valores separados por espaço em uma única linha: o saldo inicial (inteiro não negativo), 
o tipo de operação ("deposit" ou "withdraw") e o valor da operação (inteiro positivo).

Saída
Se a operação for válida, imprima o novo saldo (um inteiro). Se o saque não puder ser realizado por 
falta de saldo, imprima "Insufficient funds".

Exemplos
A tabela abaixo apresenta exemplos de entrada e saída:

Entrada	Saída
100 deposit 50	150
200 withdraw 80	120
50 withdraw 100	Insufficient funds
0 deposit 30	30

use std::io;

fn main() {
    // Lê a linha de entrada do usuário
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Erro ao ler entrada");

    // Divide a entrada em partes e faz o parse dos valores
    let parts: Vec<&str> = input.trim().split_whitespace().collect();

    //Verificar se a entrada possui exatamente 3 partes
    if parts.len() == 3 {
      //Convertendo o saldo inicial e o valor da operação para inteiros
      let mut saldo:i32 = parts[0].parse().expect("Saldo invalido");
      let operacao = parts[1];
      let valor : i32 = parts[2].parse().expect("Valor inválido");
      
      //Tratar as operações usando match
      match operacao{
        "deposit" => {
          saldo += valor;
          println!("{}", saldo);
        }
        "withdraw" => {
          if saldo >= valor {
            saldo -= valor;
            println!("{}", saldo);
          }else{
            println!("Insufficient funds");
          }
        }
        _ => {} //não fazer nada
      }
    }
}



=================================================//==============================================

Desafio 2
Desafio
Você foi contratado como desenvolvedor júnior para a equipe de tecnologia do Banco Futuro, uma 
inovadora plataforma bancária digital. Sua primeira missão é ajudar a equipe de segurança a validar 
transferências entre contas. Para garantir a integridade das operações, toda transferência deve ser 
verificada antes de ser processada. O sistema recebe uma solicitação de transferência contendo o 
número da conta de origem, o número da conta de destino e o valor a ser transferido. Sua tarefa 
é implementar uma função que valide se a transferência é permitida, seguindo as regras do banco.

Uma transferência é considerada válida se: (1) os números das contas de origem e destino são 
diferentes, (2) ambos os números de conta possuem exatamente 6 dígitos, e (3) o valor da transferência
 é um número inteiro positivo maior que zero. Se todas as condições forem atendidas, o 
 sistema deve aprovar a transferência; caso contrário, deve rejeitá-la. Implemente a validação 
 de acordo com essas regras, retornando a resposta apropriada.

Entrada
Uma única linha contendo três valores separados por espaço: o número da conta de origem, o 
número da conta de destino e o valor da transferência. Os números das contas são strings de 
dígitos e o valor é um inteiro.

Saída
Imprima "APROVADA" se a transferência for válida segundo as regras, ou "REJEITADA" caso contrário.

Exemplos
A tabela abaixo apresenta exemplos de entrada e saída:

Entrada	Saída
123456 654321 100	APROVADA
123456 123456 50	REJEITADA
12345 654321 200	REJEITADA
123456 654321 0	REJEITADA


*/
use std::io;

fn main() {
    // Lê a linha de entrada do usuário
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Erro ao ler entrada");

    // Divide a entrada em partes e remove espaços extras
    let parts: Vec<&str> = input.trim().split_whitespace().collect();

    if parts.len() == 3 {
      let conta_origem = parts[0];
      let conta_destino = parts[1];
      let valor: i32 = parts[2].parse().unwrap_or(0);
      
      //Regra 1
      let contas_diferentes = conta_origem != conta_destino;
      
      //Regra 2 
      let tamanho_valido = conta_origem.len() == 6 && conta_destino.len() == 6;
      
      //Regra 3
      let valor_valido = valor > 0;
      
      //validações
      if contas_diferentes && tamanho_valido && valor_valido {
        println!("APROVADA");
      }else{
        println!("REJEITADA");
      }
      
    }else{
      println!("REJEITADA");
    }
}