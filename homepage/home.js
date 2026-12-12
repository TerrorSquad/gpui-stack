// The quick start's Copy button: copies the commands (the prompt and the notes are drawn by CSS and left out).
// Without scripts, or without a clipboard, the button stays hidden and the commands can be selected by hand.
document.addEventListener('DOMContentLoaded', function () {
  document.querySelectorAll('[data-copy]').forEach(function (button) {
    if (!navigator.clipboard) return;
    var block = document.getElementById(button.dataset.copy);
    button.hidden = false;
    button.addEventListener('click', function () {
      var text = Array.prototype.map.call(block.querySelectorAll('.cmd, .cont'), function (c) {
        return c.textContent;
      }).join('\n');
      navigator.clipboard.writeText(text + '\n').then(function () {
        button.textContent = 'Copied';
        setTimeout(function () { button.textContent = 'Copy'; }, 1500);
      });
    });
  });
});
