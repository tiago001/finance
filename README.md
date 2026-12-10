
# Finance

Controle e acompanhe suas despesas

## Link

- [Acesse o site](https://projetofinancas.com.br)

## Demonstração

Dashboard
![image](https://github.com/tiago001/finance/assets/13805123/485b5cfd-ec30-4fbd-8efc-a8de4f0cbc87)

Despesas
![image](https://github.com/tiago001/finance/assets/13805123/d57d903e-5008-4ab4-af67-92988b1ad66a)

## Como rodar o projeto

### Pré-requisitos

- [Rust](https://www.rust-lang.org/tools/install) (versão estável)
- [Docker](https://docs.docker.com/get-docker/), ou um MySQL 8.0.23 ou mais recente já instalado
- No Linux e no macOS: compilador C, `make` e `perl`, usados para compilar o OpenSSL

### 1. Baixe o projeto

```bash
git clone https://github.com/tiago001/finance.git
cd finance
```

### 2. Configure o projeto

```bash
cp Rocket.toml.example Rocket.toml
cp .env.example .env
```

Substitua cada `CHANGE_ME`. Nas senhas, use apenas letras e números, porque uma delas vai dentro de uma URL.

| Arquivo | Campo | Valor |
|---|---|---|
| `.env` | `MYSQL_PASSWORD` | Uma senha sua para o banco |
| `.env` | `MYSQL_ROOT_PASSWORD` | Outra senha, para o administrador do banco |
| `Rocket.toml` | `url` | A mesma senha de `MYSQL_PASSWORD` |
| `Rocket.toml` | `secret_key` | Resultado de `openssl rand -base64 32` |

Esses dois arquivos contêm senhas e estão no `.gitignore`. Não faça commit deles.

### 3. Inicie o banco de dados

```bash
docker compose up -d --wait
```

Na primeira vez, o comando também cria as tabelas a partir do `schema.sql`. Ele termina quando o banco está pronto para uso.

Se preferir usar um MySQL já instalado, crie o banco `finance` e o usuário, importe o `schema.sql` e ajuste as URLs nos dois arquivos.

### 4. Rode

```bash
cargo run
```

Acesse http://localhost:8000/register e crie sua conta.

### Comandos do banco

```bash
docker compose stop       # para o banco
docker compose logs db    # mostra os logs
docker compose down       # remove o container e mantém os dados
docker compose down -v    # APAGA todos os dados e recomeça do zero
```

### Observações

- O banco precisa estar rodando também para **compilar**, porque o `sqlx` confere as consultas SQL com as tabelas. Se a compilação falhar com erro de conexão, rode `docker compose up -d --wait`.
- A lista de ações da tela de investimentos começa vazia. Ela é preenchida por uma tarefa diária à 1h (UTC), se o projeto estiver rodando nesse horário.
- As senhas do `.env` e o `schema.sql` só são aplicados na criação do banco. Alterá-los depois não muda um banco que já existe.
