async function translateText(text, from, to) {
  if (from === to) return text;
  try {
    const url = 'https://api.mymemory.translated.net/get?langpair=' + from + '|' + to + '&q=' + encodeURIComponent(text);
    const json = await (await fetch(url)).json();
    if (Number(json.responseStatus) !== 200) return '';
    return new DOMParser().parseFromString(json.responseData.translatedText, 'text/html').documentElement.textContent;
  } catch {
    return '';
  }
}
