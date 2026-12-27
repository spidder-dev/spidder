// Draws a chart with Chart.js, for chart/app.py, in the element `use=` gives. The function it returns
// takes the chart down: spidder calls it before drawing again, when the data has changed, and when the
// element leaves the page.
import Chart from "https://cdn.jsdelivr.net/npm/chart.js@4.4.1/auto/+esm";

const INK = "#18181b"; // zinc-900
const MUTED = "#71717a"; // zinc-500
const FAINT = "#a1a1aa"; // zinc-400

function dollars(value, short) {
  if (short && value >= 1000) return "$" + Math.round(value / 1000) + "k";
  return "$" + Math.round(value).toLocaleString("en-US");
}

export function drawChart(element, labels, current, previous, kind) {
  const canvas = document.createElement("canvas");
  element.append(canvas);
  const font = { family: getComputedStyle(element).fontFamily, size: 11 };
  const bars = kind === "bar";
  const datasets = [
    {
      label: "This period",
      data: current,
      borderColor: INK,
      backgroundColor: bars ? INK : "rgba(24, 24, 27, 0.06)",
      fill: !bars,
      borderWidth: 2,
      borderRadius: 4,
      tension: 0.35,
      pointRadius: 0,
      pointHoverRadius: 4,
      pointHoverBackgroundColor: INK,
    },
  ];
  if (previous.length) {
    datasets.push({
      label: "Previous period",
      data: previous,
      borderColor: FAINT,
      backgroundColor: "#d4d4d8",
      borderDash: bars ? [] : [4, 4],
      borderWidth: bars ? 0 : 1.5,
      borderRadius: 4,
      tension: 0.35,
      pointRadius: 0,
      pointHoverRadius: 3,
      pointHoverBackgroundColor: FAINT,
    });
  }
  const chart = new Chart(canvas, {
    type: bars ? "bar" : "line",
    data: { labels, datasets },
    options: {
      maintainAspectRatio: false,
      animation: { duration: 250 },
      interaction: { mode: "index", intersect: false },
      plugins: {
        legend: { display: false },
        tooltip: {
          backgroundColor: INK,
          padding: 10,
          cornerRadius: 8,
          titleFont: font,
          bodyFont: font,
          callbacks: { label: (item) => ` ${item.dataset.label}: ${dollars(item.parsed.y, false)}` },
        },
      },
      scales: {
        x: {
          grid: { display: false },
          border: { display: false },
          ticks: { color: MUTED, font, maxRotation: 0, autoSkipPadding: 16 },
        },
        y: {
          beginAtZero: true,
          grid: { color: "#f4f4f5" },
          border: { display: false },
          ticks: { color: MUTED, font, maxTicksLimit: 5, callback: (value) => dollars(value, true) },
        },
      },
    },
  });
  return () => {
    chart.destroy();
    canvas.remove();
  };
}
