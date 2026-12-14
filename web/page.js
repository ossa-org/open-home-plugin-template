const main = document.querySelector("main");
const template = document.querySelector("template");
const chosen = new URLSearchParams(location.search).get("lamp");

/** The words of the portal's language, with the English text as the key. */
async function wordsOf(language) {
  const answer = language && language !== "en" ? await fetch(`languages/${language}.json`) : null;
  return answer?.ok ? answer.json() : {};
}

let words = await wordsOf(document.documentElement.lang);
const say = (text) => words[text] ?? text;

async function ask(path, value) {
  const answer = await fetch(path, {
    method: value === undefined ? "GET" : "POST",
    headers: { "content-type": "application/json" },
    body: value === undefined ? undefined : JSON.stringify(value),
  });
  if (!answer.ok) {
    throw new Error(`${path} answered ${answer.status}`);
  }
  return value === undefined ? answer.json() : undefined;
}

function card({ id, title, area, lamp, mayChange }) {
  const section = template.content.cloneNode(true).querySelector("section");
  const [button, name, place, level] = section.children;
  const write = (property, value) => ask(`api/lamps/${id}/${property}`, value).then(show, complain);
  section.id = id;
  name.textContent = say(title);
  place.textContent = say(area);
  button.ariaPressed = String(lamp.on);
  button.ariaLabel = say(title);
  button.disabled = level.disabled = !mayChange;
  button.addEventListener("click", () => write("on", !lamp.on));
  level.ariaLabel = say("Brightness");
  level.value = lamp.brightness;
  level.addEventListener("change", () => write("brightness", level.valueAsNumber));
  return section;
}

function complain(error) {
  console.error(error);
  const text = document.createElement("p");
  text.role = "alert";
  text.textContent = say("The lamps are out of reach");
  main.replaceChildren(text);
}

async function show() {
  const lamps = await ask("api/lamps");
  const focused = document.activeElement?.closest("section")?.id;
  main.replaceChildren(...lamps.filter(({ id }) => !chosen || id === chosen).map(card));
  document.getElementById(focused)?.querySelector("button").focus();
}

window.addEventListener("open-home", async ({ detail }) => {
  words = await wordsOf(detail.language);
  await show().catch(complain);
});
const changes = new EventSource("api/changes");
changes.onopen = changes.onmessage = () => show().catch(complain);
changes.onerror = () => complain(new Error("the connection ended"));
