const button = document.querySelector(".copy");
const [icon, mark] = button.querySelectorAll("img");
const copied = document.querySelector(".copied");
const code = document.querySelector(".install code");
let wait;

if (navigator.clipboard) {
  button.hidden = false;
}

button.addEventListener("click", async () => {
  let done = true;
  try {
    await navigator.clipboard.writeText(code.textContent);
  } catch {
    done = false;
    // No tick on a fail: select the line so the user can copy by hand.
    getSelection().selectAllChildren(code);
  }
  icon.hidden = done;
  mark.hidden = !done;
  copied.textContent = done ? "Copied" : "Not copied";
  clearTimeout(wait);
  wait = setTimeout(() => {
    icon.hidden = false;
    mark.hidden = true;
    copied.textContent = "";
  }, 2000);
});
