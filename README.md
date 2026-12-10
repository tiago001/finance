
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

O comando termina quando o banco está pronto para uso. Se preferir usar um MySQL já instalado, crie o banco `finance` e um usuário com todas as permissões nele, e ajuste as URLs nos dois arquivos.

Depois, crie as tabelas:

```bash
cargo run -p migration
```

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

### Mudanças no banco (migrations)

As tabelas são definidas pelos arquivos da pasta `migrations/`. Ao iniciar, o projeto aplica sozinho os que ainda faltam no banco, e cada um roda uma única vez.

Para mudar a estrutura:

1. Crie um arquivo com o próximo número, por exemplo `migrations/0003_descricao.sql`.
2. Rode `cargo run -p migration` **antes** de compilar o projeto.

Nunca altere um arquivo que já foi aplicado: o projeto deixa de iniciar. Para corrigir algo, crie outro.

Se uma migration falhar, o projeto não inicia e mostra o erro no log. O MySQL não desfaz o que ela já tinha alterado, e as próximas tentativas param com `Dirty` ou `partially applied`. Para resolver:

1. Desfaça no banco a parte que foi aplicada, se houver.
2. Corrija o arquivo.
3. Rode `DELETE FROM _sqlx_migrations WHERE success = 0;` no banco.
4. Rode `cargo run -p migration` de novo.

Em produção, faça um backup do banco antes de publicar uma versão com migrations novas.

### Observações

- O banco precisa estar rodando também para **compilar**, porque o `sqlx` confere as consultas SQL com as tabelas. Se a compilação falhar com erro de conexão, rode `docker compose up -d --wait`. Se falhar por falta de uma tabela ou coluna, rode `cargo run -p migration`.
- A lista de ações da tela de investimentos começa vazia. Ela é preenchida por uma tarefa diária à 1h (UTC), se o projeto estiver rodando nesse horário.
- As senhas do `.env` só são aplicadas na criação do banco. Alterá-las depois não muda um banco que já existe.
