# Política de segurança

**Não publique vulnerabilidades em issues, discussões, pull requests ou logs de CI.** Mesmo um teste de regressão pode revelar a falha antes da correção.

## Como relatar em privado

1. Na página oficial do repositório no GitHub, se disponível, abra **Security → Report a vulnerability**. Confira se o destino é o projeto original e se o formulário é privado. Consulte o [guia do GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately).
2. Se essa opção estiver ausente, use um contato privado publicado pela manutenção para solicitar um canal seguro. Sem contato disponível, peça apenas a habilitação de relatos privados, sem indicar componente, impacto, evidência ou existência de uma falha específica.
3. Compartilhe os detalhes somente depois de confirmar o canal privado. Este repositório ainda não indica um e-mail dedicado.

## O que incluir

- Commit ou versão, ambiente, componente e perfil de acesso usado.
- Comportamento observado, resultado esperado e possível impacto.
- Passos mínimos para reproduzir em um projeto descartável com dados fictícios.
- Diagnósticos sanitizados e uma forma de contato para esclarecer dúvidas.

Não envie credenciais, projetos de terceiros ou arquivos pessoais. Interrompa a reprodução se encontrar dados de outra pessoa.

## Escopo e acompanhamento

A referência para triagem é a branch `main`. Ainda não há versões publicadas com suporte de segurança declarado. Se o problema ocorreu em uma revisão anterior, indique qual.

Os perfis `Access::Read` e `Access::Control` são definidos por um integrador confiável dentro do processo. Eles não autenticam clientes externos. Relate, por exemplo, uma alteração de cena aceita com perfil de leitura.

A manutenção avalia o impacto em privado e combina a divulgação com quem enviou o relato. Aguarde essa coordenação antes de publicar detalhes técnicos.
