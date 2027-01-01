# Privacidade

O Barre é um programa de e-mail que funciona no seu computador. Ele não tem contas de usuário, seus e-mails nunca passam por um servidor nosso e não recebemos nada do aplicativo, a menos que você aceite as estatísticas anônimas. Esta página descreve em detalhes o que o aplicativo e este site fazem com os dados, quem mais está envolvido e o que você mesmo pode decidir.

Última alteração a 1 de janeiro de 2027.

## Seus e-mails

O Barre se conecta diretamente aos servidores do seu provedor de e-mail. Ele recebe e-mails por IMAP e os envia por SMTP. Essas conexões são sempre criptografadas, e o Barre recusa servidores sem criptografia. Nenhum e-mail passa, em momento algum, por um servidor nosso.

O Barre guarda uma cópia no seu computador para que você possa ler e pesquisar com rapidez. Por padrão, são os e-mails do último ano. Você pode alterar esse período em cada conta. O banco de dados e os anexos são criptografados. Quem puder usar o seu computador enquanto a sua sessão estiver aberta também poderá abrir o Barre, a menos que você ative o bloqueio do aplicativo com uma frase secreta.

O seu provedor também guarda os seus e-mails. Para isso vale a política de privacidade dele. O que você faz no Barre, por exemplo arquivar, excluir ou marcar como lido, também acontece no provedor.

## Anexos, impressão e arquivos salvos

O próprio Barre mostra imagens, PDFs e arquivos de texto, em um processo separado, sem acesso à rede. Se você abre um anexo em outro programa, o Barre coloca uma cópia não criptografada na pasta dele. O Barre exclui essa cópia quando é bloqueado, encerrado ou reiniciado. Os arquivos que você mesmo salva ou imprime como PDF não são criptografados e permanecem até que você os exclua.

## Senhas e login

As senhas ficam no banco de dados criptografado no seu computador. A chave dele fica no cofre de senhas do seu sistema: no Windows, o Gerenciador de Credenciais; no macOS, o Acesso às Chaves; e no Linux, o GNOME Keyring ou o KWallet. O Barre só mostra uma senha aos servidores de e-mail da respectiva conta.

Se você entra com o Google ou a Microsoft, isso acontece no seu navegador, na página deles. O Barre nunca vê essa senha. Ele recebe os chamados tokens e os usa apenas para ler, enviar e organizar os seus e-mails. O token permanente fica no banco de dados criptografado. Se você remove a conta, o Barre exclui os tokens e avisa ao Google que eles não valem mais. Com isso, o Barre também é desconectado nos seus outros computadores. A Microsoft não oferece um meio para isso. Você pode remover o Barre nas configurações da sua conta da Microsoft.

Com os dados obtidos das APIs do Google, o Barre segue a [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), incluindo as regras de uso limitado (“Limited Use”).

## Como encontrar os servidores

O Barre conhece os servidores de muitos provedores. Se não conhece o domínio do seu endereço, ele consulta esse domínio e a lista pública da Mozilla em autoconfig.thunderbird.net. Ambos passam a conhecer o domínio e o seu endereço IP, mas não o seu endereço de e-mail nem a sua senha.

## Imagens nos e-mails

Ao abrir um e-mail, nada é carregado da internet. Muitos e-mails contêm imagens que ficam em um servidor do remetente. Se elas são carregadas, o remetente fica sabendo o seu endereço IP e que você abriu o e-mail. No caso de uma newsletter, ele também fica sabendo o tamanho da sua janela e a nitidez da sua tela. Por isso o Barre pergunta antes. Você pode permitir imagens para determinados remetentes ou sempre. Ao carregá-las, o Barre não envia cookies e não revela de que página você vem.

Os links só se abrem no seu navegador quando você clica. Antes disso, o Barre remove os complementos conhecidos que servem para rastrear você. O cancelamento de uma newsletter também só acontece quando você clica. O remetente fica sabendo, então, que você cancelou a inscrição.

## Logotipos de empresas

O Barre só mostra logotipos de remetentes que o seu provedor verificou. Muitos logotipos já vêm com o Barre, e para esses ninguém é consultado. Os outros o Barre busca nos sites das próprias empresas, mais ou menos uma vez por mês. Por padrão, são apenas empresas conhecidas e remetentes em que você confia. O site vê o seu endereço IP e que um programa de e-mail está consultando. Ele não fica sabendo quais e-mails você tem, nem o seu endereço.

Se você escolhe logotipos para todas as empresas, o Barre consulta imediatamente até 200 empresas das quais você tem e-mails. Em “Privacidade”, você também pode desativar os logotipos por completo.

## IA

A IA fica desligada até ligares tu um serviço. Mesmo depois, o Barre só envia algo quando clicas, ou para os resumos que tu próprio ativas:

- Ao resumir, o texto do e-mail, o assunto e o nome do remetente vão para o serviço. Uma pergunta sobre o e-mail envia tudo isso de novo, junto com a sua pergunta e as respostas anteriores.
- Ao escrever com IA, o seu pedido, o seu texto e o e-mail que você está respondendo vão para o serviço.
- Os resumos na lista ficam desligados até os ativares. Então o Barre envia sozinho ao serviço os e-mails novos não lidos da caixa de entrada e sem newsletters: o texto, o assunto e o nome do remetente. Tu escolhes quantos por dia, ou sem limite. Se escolheres «Todos», envia todas as mensagens da caixa de entrada, também as lidas, as antigas e os boletins. Se ligares os resumos das mensagens abertas, cada mensagem que abrires é enviada.

Os dados vão diretamente do seu computador para o serviço que você escolheu: Anthropic, OpenAI, OpenRouter ou Google. Valem a política de privacidade dele e as configurações da sua conta lá. O Barre instrui a OpenAI a não guardar a resposta. Instrui o OpenRouter a usar apenas empresas que não coletam o que recebem. Com o Ollama, tudo fica no seu computador.

Para uma assinatura do Claude, o Barre inicia o Claude Code que está instalado no seu computador. Ele recebe do Barre apenas o texto e não pode usar ferramentas. Por conta própria, ele informa à Anthropic algumas coisas sobre o seu computador, por exemplo a versão do sistema e o nome da pasta em que é executado.

As chaves e os logins ficam no banco de dados criptografado. Quando você desconecta um serviço, o Barre os exclui e avisa ao ChatGPT que o login não vale mais. O ChatGPT reconhece o Barre neste computador por um número aleatório. Esse número permanece até que você redefina o Barre.

## Atualizações

O Barre procura uma nova versão quando é iniciado, quando você fecha ou reabre a janela, quando é encerrado e a cada quatro horas. Para isso, ele consulta o GitHub ou o servidor de atualização da sua versão. No Windows, uma tarefa do instalador também pode fazer isso enquanto o Barre está fechado. No instalador, você pode desmarcar essa opção. O servidor vê o seu endereço IP e que o Barre está consultando. O Barre não envia número de versão, nem identificador seu, nem nada sobre os seus e-mails.

## Estatísticas anônimas

Algumas versões do Barre perguntam uma vez se você quer ser contado. Nada é enviado sem o seu sim, e você pode desativar em Privacidade. Então o Barre envia no máximo uma vez por dia sua versão, seu sistema, o idioma dele e se este é o seu primeiro aviso de todos, da semana ou do mês. Não envia identificador, endereço nem nada sobre seus e-mails.

O aviso vai para um pequeno contador nosso na Cloudflare, nos EUA. A Cloudflare vê seu endereço IP e deduz dele o país. O contador guarda apenas somas, nem o endereço nem o aviso. [Política de privacidade da Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notificações e ortografia

Uma notificação mostra o remetente, o assunto e o começo do e-mail. O seu sistema pode mostrá-la na tela de bloqueio. Você pode limitar ou desativar isso nas configurações de notificações. O Barre retira as notificações quando é bloqueado ou encerrado.

A ortografia é verificada no seu computador: pelo Windows, pelo macOS ou, no Linux, pelo próprio Barre. Uma palavra que você adiciona vai para o dicionário do seu sistema e, no Linux, para um arquivo do Barre. Nenhum dos dois é criptografado.

## Registros e falhas

O Barre grava um registro no seu computador. Ele não contém o conteúdo de e-mails, nem endereços, nem senhas. O Barre não envia relatórios de falhas.

## Este site

Este site não usa cookies, não conta visitantes e não carrega nada de outras empresas. As fontes e as imagens fazem parte do próprio site. Na página inicial, um pequeno script lê o idioma do seu dispositivo e abre a página correspondente. Ele não guarda nem envia nada.

O site está hospedado no GitHub Pages, um serviço da GitHub, Inc. nos Estados Unidos. O GitHub registra o endereço IP dos visitantes e o guarda por motivos de segurança. Os downloads também vêm do GitHub. Nós não vemos esses endereços IP. Saiba mais na [declaração de privacidade do GitHub](https://docs.github.com/pt/site-policy/privacy-policies/github-general-privacy-statement).

Se você nos escreve no GitHub, por exemplo em uma issue, isso é público. Por favor, não publique lá senhas nem e-mails privados.

## Excluir seus dados

Se você remove uma conta do Barre, os e-mails e o login dela desaparecem deste computador. Se você redefine o Barre, o banco de dados, todos os arquivos, as chaves e os tokens são removidos. Nos dois casos, os seus e-mails continuam no provedor. Na desinstalação no Windows, aparece uma pergunta sobre excluir também os e-mails.

Não temos nenhum dado sobre você vindo do aplicativo. Por isso não há nada que possamos entregar a você, corrigir ou excluir. Para dados que estejam com o seu provedor de e-mail, o GitHub ou um serviço de IA, fale diretamente com eles.

## Responsabilidade

O Barre é um software gratuito e de código aberto. Você o recebe como ele é, sem nenhuma garantia, expressa ou implícita. Ninguém promete que ele não tenha erros, que seja seguro, que funcione sempre ou que sirva para uma finalidade específica. Nenhuma entidade independente verificou a sua segurança. Não há direito a suporte, correção de erros ou atualizações, nem a que o Barre ou este site continuem existindo.

Você usa o Barre e este site exclusivamente por sua conta e risco. Só você é responsável pelas cópias de segurança dos seus e-mails, pela segurança do seu computador e das suas senhas e por verificar se um e-mail importante foi realmente enviado ou recebido. Não confie apenas no Barre se um erro puder causar danos.

Na medida permitida pela lei, fica excluída toda responsabilidade do operador e de todos os que colaboram com o Barre, seja qual for o fundamento jurídico. Isso vale em especial para:

- e-mails perdidos, danificados, atrasados, enviados incorretamente ou não enviados, e dados perdidos,
- prazos perdidos, lucros cessantes, interrupção do trabalho e outros danos indiretos,
- ataques, software malicioso, e-mails falsificados e acessos por terceiros,
- respostas erradas ou incompletas de uma IA e erros em guias, traduções e outros conteúdos,
- falhas, mudanças, custos e regras de provedores de e-mail, do GitHub, de serviços de IA e de outros,
- sites de terceiros para os quais o Barre ou este site apontam ou aos quais se conectam.

Permanece apenas a responsabilidade que a lei não permite excluir, por exemplo em caso de dolo, culpa grave ou danos à vida, à integridade física ou à saúde. Se uma parte desta seção for inválida, as outras partes continuam valendo. As condições completas estão nas licenças [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) e [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contato

O operador deste site pode ser contatado por e-mail, mas apenas para assuntos importantes: privacidade, questões jurídicas e problemas de segurança. As solicitações sobre privacidade são respondidas. Nenhuma outra mensagem é respondida. Não há suporte por e-mail, nem ajuda para configurar ou usar o Barre, nem resposta a publicidade, ofertas ou pedidos.

Se você escreve, o operador recebe o seu endereço e a sua mensagem. A Apple os transmite e guarda, porque o endereço é do iCloud. Eles são usados apenas para tratar da sua solicitação. O endereço está no fim desta página.

## Alterações e detalhes técnicos

Se o Barre muda, esta página também muda. Todas as versões anteriores são públicas no [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Cada conexão que o Barre estabelece e como ela é protegida está descrita, em inglês, em [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). O código-fonte é aberto, e qualquer pessoa pode verificar isso.
