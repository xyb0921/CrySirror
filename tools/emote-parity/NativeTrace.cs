// Development probe for the private FreeMote ViewerMirror v0.4.4.3 reference.
// Build beside that tool in a private directory. The desktop player does not load it.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Windows.Forms;
using FreeMote;
using FreeMote.Psb;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

internal static class NativeTrace
{
    // Keep a model's attachment point and output gains. Without forces the
    // first bob stays at its initial position, so its two outputs expose
    // movement of the attachment independently of the spring integration.
    static void MakeAnchorObserver(string input, string output, string verticalLabel)
    {
        PSB model;
        using (var stream = File.OpenRead(input)) model = new PSB(stream);
        var metadata = (PsbDictionary)((PsbDictionary)model.Root)["metadata"];
        var controls = (PsbList)metadata["hairControl"];
        var control = controls.OfType<PsbDictionary>().Single(item =>
            item.ContainsKey("var_ud") && item["var_ud"].ToString() == verticalLabel);
        var initial = (PsbDictionary)control["param"];
        if (((PsbList)initial["p"]).Count != 2 || ((PsbList)initial["pv"]).Count != 2)
            throw new InvalidDataException("Expected a serialized two-bob hair controller");

        var param = new PsbDictionary();
        foreach (var field in initial) param[field.Key] = field.Value;
        var velocities = new PsbList();
        for (int i = 0; i < 2; i++)
            velocities.Add(new PsbDictionary {
                { "x", new PsbNumber(0) }, { "y", new PsbNumber(0) }, { "z", new PsbNumber(0) }
            });
        param["pv"] = velocities;
        control["param"] = param;
        foreach (string field in new[] { "b_rate", "gravity", "bend_vol", "ud_eft" })
        {
            control[field] = new PsbNumber(0);
            if (param.ContainsKey(field)) param[field] = new PsbNumber(0);
        }
        model.Merge();
        var bytes = model.Build();
        using (var stream = new FileStream(output, FileMode.CreateNew, FileAccess.Write))
            stream.Write(bytes, 0, bytes.Length);
    }

    static readonly Type Mirror = Assembly.LoadFrom(Path.Combine(
        AppDomain.CurrentDomain.BaseDirectory, "ViewerMirrorRenderTest.exe"))
        .GetType("ViewerMirrorRenderTest.Program", true);

    static object Reference(string name, params object[] args)
    {
        var method = Mirror.GetMethod(name, BindingFlags.NonPublic | BindingFlags.Static);
        if (method == null) throw new MissingMethodException(Mirror.FullName, name);
        return method.Invoke(null, args);
    }

    [STAThread]
    static void Main(string[] args)
    {
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
        Reference("ConfigureRuntimeSearchPath");
        if (args.Length == 4 && args[0] == "--observe-hair")
        {
            MakeAnchorObserver(args[1], args[2], args[3]);
            return;
        }
        if (args.Length != 3) throw new ArgumentException(
            "NativeTrace --prepare installed.psb prepared.psb | --fixed-blink prepared.psb fixture.psb | " +
            "--observe-hair prepared.psb fixture.psb vertical-label | prepared.psb case.json output");
        if (args[0] == "--fixed-blink")
        {
            // A separate experiment with authored blink duration and transitions.
            // Pin only the random interval so the two independent probes can
            // exercise the same automatic closure on the same update.
            FreeMote.Psb.PSB model;
            using (var input = File.OpenRead(args[1]))
                model = new FreeMote.Psb.PSB(input);
            var metadata = (FreeMote.Psb.PsbDictionary)((FreeMote.Psb.PsbDictionary)model.Root)["metadata"];
            var eyes = (FreeMote.Psb.PsbList)metadata["eyeControl"];
            int changed = 0;
            foreach (var eye in eyes.OfType<FreeMote.Psb.PsbDictionary>())
            {
                if (!eye.ContainsKey("blinkIntervalMin") || !eye.ContainsKey("blinkIntervalMax"))
                    continue;
                eye["blinkIntervalMax"] = eye["blinkIntervalMin"];
                changed++;
            }
            if (changed == 0) throw new InvalidDataException("No eye control with a blink interval");
            model.Merge();
            var fixture = model.Build();
            using (var stream = new FileStream(args[2], FileMode.CreateNew, FileAccess.Write))
                stream.Write(fixture, 0, fixture.Length);
            return;
        }
        if (args[0] == "--prepare")
        {
            var result = Reference("BuildViewerProcessedPsb", Path.GetFullPath(args[1]));
            string temp = (string)result.GetType().GetField("TempPsbPath").GetValue(result);
            try { File.Copy(temp, args[2], false); }
            finally { File.Delete(temp); }
            return;
        }
        var plan = JObject.Parse(File.ReadAllText(args[1]));
        uint clearArgb = 0;
        if (plan["background_rgba"] != null)
        {
            var rgba = (JArray)plan["background_rgba"];
            if (rgba.Count != 4 || rgba.Any(c => c.Type != JTokenType.Integer || (long)c < 0 || (long)c > 255))
                throw new InvalidDataException("background_rgba requires four bytes");
            clearArgb = ((uint)rgba[3] << 24) | ((uint)rgba[0] << 16) | ((uint)rgba[1] << 8) | (uint)rgba[2];
        }
        int? tickMs = (int?)plan["tick_ms"];
        if (tickMs.HasValue && (tickMs.Value < 1 || tickMs.Value > UInt16.MaxValue))
            throw new InvalidDataException("tick_ms must be a positive 16-bit integer");
        Func<long, long> timeMs = tick => tickMs.HasValue ? tick * tickMs.Value : tick * 1000 / 60;
        var schedule = plan["update_times_ms"] as JArray;
        if (plan["update_times_ms"] != null && plan["update_times_ms"].Type != JTokenType.Null)
        {
            long updates = plan["steps"].Sum(step => (long)step["frames"]);
            if (tickMs.HasValue || schedule == null || schedule.Count != updates + 1
                || schedule.Count == 0 || schedule.Any(t => t.Type != JTokenType.Integer))
                throw new InvalidDataException("update_times_ms needs one initial zero and one integer per update, without tick_ms");
            var times = schedule.Values<long>().ToArray();
            if (times[0] != 0 || times.Skip(1).Where((t, i) => t < times[i] || t - times[i] > Int32.MaxValue).Any())
                throw new InvalidDataException("update_times_ms must start at zero and have nonnegative 32-bit intervals");
            timeMs = tick => times[checked((int)tick)];
        }
        if (Directory.Exists(args[2])) throw new IOException("Use a new trace directory.");
        var output = Directory.CreateDirectory(args[2]).FullName;
        using (var host = (Form)Reference("CreateHiddenHost"))
        using (var engine = new Emote(host.Handle, 1280, 720, true))
        using (var log = File.CreateText(Path.Combine(output, "trace.jsonl")))
        {
            engine.EmoteInit();
            try
            {
                // Supply the same privately prepared bytes to both probes.
                var player = engine.CreatePlayer("reference", Path.GetFullPath(args[0]));
                player.SetScale((float)plan["scale"], 0, 0);
                player.SetCoord((float)plan["coord"][0], (float)plan["coord"][1], 0, 0);
                if (plan["physics_gains"] != null)
                {
                    var gains = plan["physics_gains"] as JArray;
                    if (plan["physics_scale"] != null || gains == null || gains.Count != 3)
                        throw new InvalidDataException("physics_gains requires hair, bust and parts gains");
                    player.SetHairScale((float)gains[0]);
                    player.SetBustScale((float)gains[1]);
                    player.SetPartsScale((float)gains[2]);
                }
                else if (plan["physics_scale"] != null)
                {
                    float gain = (float)plan["physics_scale"];
                    player.SetHairScale(gain);
                    player.SetBustScale(gain);
                    player.SetPartsScale(gain);
                }
                player.SetSmoothing(true);
                player.Show();
                player.StopTimeline("");
                string previous = null;
                var overlays = new List<string>();
                long elapsed = 0;
                int stage = 0;
                foreach (JObject step in plan["steps"])
                {
                    if (step["packed_color"] != null)
                        player.SetColor((uint)step["packed_color"], 0, 0);
                    if (step["scale"] != null) player.SetScale((float)step["scale"], 0, 0);
                    if (step["coord"] != null)
                        player.SetCoord((float)step["coord"][0], (float)step["coord"][1], 0, 0);
                    if (step["action"] != null)
                    {
                        if (previous != null)
                        {
                            if ((bool?)step["stop_previous"] == true) player.StopTimeline(previous);
                            else player.FadeOutTimeline(previous, 24, 1);
                        }
                        previous = player.GetMainTimelineLabelAt((uint)step["action"]);
                        player.FadeInTimeline(previous, 24, 1);
                    }
                    if (step["overlays"] != null)
                    {
                        foreach (string old in overlays) player.StopTimeline(old);
                        overlays.Clear();
                        foreach (uint index in step["overlays"])
                        {
                            var label = player.GetDiffTimelineLabelAt(index);
                            // The viewer enumerates the difference bank but plays in parallel (bit 0).
                            player.PlayTimeline(label, (TimelinePlayFlags)1);
                            overlays.Add(label);
                        }
                    }
                    foreach (var v in (JObject)step["set"] ?? new JObject())
                        player.SetVariable(v.Key, (float)v.Value, 0, 0);
                    if ((bool?)step["update_zero"] == true) engine.Update(0);
                    var samples = new HashSet<int>(step["samples"].Values<int>());
                    var images = new HashSet<int>((step["images"] ?? new JArray()).Values<int>());
                    if (!images.IsSubsetOf(samples) || samples.Any(n => n < 0 || n > (int)step["frames"]))
                        throw new InvalidDataException("Invalid trace samples");
                    long from = elapsed;
                    for (int n = 0; n <= (int)step["frames"]; ++n)
                    {
                        if (n > 0)
                        {
                            int ms = checked((int)(timeMs(from+n) - timeMs(from+n-1)));
                            engine.Update(ms);
                        }
                        if (!samples.Contains(n)) continue;
                        var values = new SortedDictionary<string, float>(StringComparer.Ordinal);
                        for (uint i = 0; i < player.CountVariables(); ++i)
                        {
                            var label = player.GetVariableLabelAt(i);
                            values[label] = player.GetVariable(label);
                        }
                        var requested = new SortedDictionary<string, float>(StringComparer.Ordinal);
                        foreach (string label in plan["read_variables"] ?? new JArray())
                            requested[label] = player.GetVariable(label);
                        var active = new List<string>();
                        var weights = new SortedDictionary<string, float>(StringComparer.Ordinal);
                        for (uint i = 0; i < player.CountPlayingTimelines(); ++i)
                        {
                            string timeline = player.GetPlayingTimelineLabelAt(i);
                            active.Add(timeline);
                            weights[timeline] = player.GetTimelineBlendRatio(timeline);
                        }
                        log.WriteLine(JsonConvert.SerializeObject(new {
                            packed_color = player.GetColor(),
                            stage, frame = n, elapsed_ms = timeMs(from+n),
                            action = previous, active, values, weights, requested,
                            gains = new { hair = player.GetHairScale(), bust = player.GetBustScale(), parts = player.GetPartsScale() }
                        }));
                        if (images.Contains(n))
                        {
                            var pixels = clearArgb == 0
                                ? Reference("CaptureViaCanvasTexture", engine, 1280, 720)
                                : Reference("CaptureViaCanvasTextureOver", engine, 1280, 720, clearArgb);
                            Reference("SavePixelsToPng", pixels, 1280, 720,
                                Path.Combine(output, stage + "-" + n + ".png"));
                        }
                    }
                    elapsed += (int)step["frames"];
                    ++stage;
                }
            }
            finally { engine.D3DRelease(); }
        }
    }
}
