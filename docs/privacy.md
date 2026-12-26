# Privacy

Barre runs on your computer. We have no server and receive nothing: no mail, no
passwords, no usage data.

- Your mail moves between your computer and your mail provider.
- It is stored encrypted on your computer. "Reset Barre" removes it.
- An attachment that you open is copied unencrypted into Barre's folder for the
  other program. Barre deletes the copy when it locks or ends.
- A notification of new mail shows the sender, the subject and how the mail starts.
  Windows may show it on its lock screen. You can turn this off under Notifications.
  Barre takes notifications back when it locks or ends.
- Spelling is checked by Windows on your computer. A word that you add with
  "Learn Spelling" goes into the dictionary of Windows, which is not encrypted.
- Images in a mail lie on the sender's server. Loading them shows the sender your
  IP address and that you opened the mail, and from a newsletter also how large
  your window is. Barre asks first, unless you trust the sender or chose to always
  load them.
- Barre shows company logos only for senders that your provider checked. Many
  logos come with Barre, and showing one asks nobody. Barre gets the others from the
  companies' own websites, about once a month each: from well-known companies, or
  from all if you choose so. Choosing all asks right away for up to 200 companies
  whose mail you have. A website sees your IP address, as with any visit, but not
  that you got or opened a mail. You can turn logos off under Privacy.
- AI is off until you connect one under "AI" in the settings. Then nothing is sent
  until you click. "Summarize" sends the text of that mail, its subject and the name of
  the sender to the AI you connected. A question about the mail sends the same again, with
  the question and the answers so far. "Write with AI" sends what you ask for, your text
  and the mail you answer.
  - With Ollama all of this stays on your computer.
  - ChatGPT and OpenAI are told not to store the answer. OpenRouter is told to use only
    companies that do not collect what they get. For everything else the rules of the
    service and the settings of your account there count.
  - For your Claude subscription, Barre starts the Claude Code on your computer. It
    gets the text and nothing else from Barre, and may not use any tools. It tells
    Anthropic some things about your computer by itself, such as the version of Windows
    and the name of the folder it runs in.
  - Keys and sign-ins stay in the encrypted database on your computer. "Disconnect"
    deletes them and tells ChatGPT that its sign-in no longer counts. ChatGPT knows
    Barre on this computer by a random number, which stays until you reset Barre.
- "Speak a mail" uses the microphone only while its panel says "Listening". Your voice
  is turned into words on your computer and then forgotten. It never leaves the
  computer. The words, and the open mail if you speak about it, go to the AI you
  connected. The speech model comes once from huggingface.co, after you click.
- With Google or Microsoft sign-in, the tokens stay on your computer and are
  used only to read, send and organize your mail. Removing the account deletes them.
  Google is told that they no longer count, which also signs out Barre on your
  other computers. Microsoft has no way to tell it: you can remove Barre in the
  settings of your Microsoft account.
- Barre's use of data from Google APIs follows the
  [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy),
  including the Limited Use requirements.
- If you allow it, Barre asks at each start and once a day whether there is a newer
  version. The server, and the one it sends Barre on to for a file, see your IP
  address, as with any website. Barre sends no version, no number of yours and
  nothing about your mail.
- Every other connection Barre makes is listed in [security.md](security.md).
