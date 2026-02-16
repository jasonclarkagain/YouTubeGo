import React, { useState, useEffect } from "react";
import { Shield, Zap, Activity, Cpu, Lock, ChevronRight } from "lucide-react";

export default function App(): JSX.Element {
  const [progress, setProgress] = useState<number>(0);
  const [scanning, setScanning] = useState<boolean>(false);

  const startScan = () => {
    if (scanning) return;
    setScanning(true);
    setProgress(0);
  };

  useEffect(() => {
    if (!scanning) return;

    const interval = setInterval(() => {
      setProgress((prev) => {
        if (prev >= 100) {
          clearInterval(interval);
          setScanning(false);
          return 100;
        }
        return prev + 5;
      });
    }, 80);

    return () => clearInterval(interval);
  }, [scanning]);

  return (
    <div className="min-h-screen bg-[#020202] text-white font-sans overflow-x-hidden selection:bg-cyan-500/30">
      
      {/* Background */}
      <div
        className="fixed inset-0 z-0 opacity-50"
        style={{
          backgroundImage:
            'url("https://images.unsplash.com/photo-1555680202-c86f0e12f086?q=80&w=2070&auto=format&fit=crop")',
          backgroundSize: "cover",
          backgroundPosition: "center",
        }}
      />
      <div className="fixed inset-0 z-10 bg-gradient-to-tr from-black via-black/80 to-transparent pointer-events-none" />
      <div className="fixed inset-0 z-10 bg-[radial-gradient(circle_at_20%_30%,rgba(0,255,255,0.05),transparent_50%)] pointer-events-none" />

      {/* Header */}
      <nav className="relative z-50 flex items-center justify-between px-10 py-8 border-b border-white/5 backdrop-blur-xl bg-black/20">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 bg-cyan-500/10 border border-cyan-500/20 rounded-lg flex items-center justify-center">
            <Shield className="w-6 h-6 text-cyan-400" />
          </div>
          <span className="text-2xl font-black tracking-tighter uppercase italic">
            ContentGuard
          </span>
        </div>
      </nav>

      {/* Main */}
      <main className="relative z-20 max-w-7xl mx-auto px-10 pt-28 pb-40">
        <div className="grid lg:grid-cols-2 gap-20 items-center">

          {/* Left Column */}
          <div className="space-y-12">
            <div className="space-y-6">
              <h1 className="text-7xl font-black leading-tight tracking-tighter italic">
                UPLOAD.<br />
                <span className="text-transparent bg-clip-text bg-gradient-to-r from-cyan-400 to-purple-500">
                  SCAN.
                </span><br />
                PUBLISH.
              </h1>
              <p className="text-lg text-gray-400 max-w-md font-medium leading-relaxed border-l-2 border-cyan-500/30 pl-6">
                Detect policy risks before you go live. Private. Frame-accurate.
                Built for modern creators.
              </p>
            </div>

            <div className="flex gap-6">
              <button
                onClick={startScan}
                className="flex items-center gap-4 bg-cyan-500 text-black px-8 py-4 rounded-sm font-black uppercase tracking-widest hover:bg-cyan-400 transition-all"
              >
                Start Free Scan
                <Zap className="w-5 h-5" />
              </button>

              <button className="flex items-center gap-3 bg-white/5 border border-white/10 px-8 py-4 rounded-sm font-black uppercase tracking-widest hover:bg-white/10 transition-all">
                View Demo
                <ChevronRight className="w-5 h-5" />
              </button>
            </div>

            {/* Status Cards */}
            <div className="grid grid-cols-3 gap-6 pt-10">
              {[
                { icon: Activity, label: "Scan Status", val: scanning ? "Scanning" : "Ready", color: "text-cyan-400" },
                { icon: Cpu, label: "Est. Time", val: "~2 min", color: "text-purple-400" },
                { icon: Lock, label: "Privacy", val: "On-device", color: "text-rose-400" }
              ].map((item, i) => (
                <div key={i} className="bg-black/40 border border-white/5 p-5 rounded-2xl backdrop-blur-md">
                  <item.icon className={`w-5 h-5 ${item.color} mb-4`} />
                  <p className="text-[10px] font-black uppercase text-gray-500 tracking-widest mb-1">
                    {item.label}
                  </p>
                  <p className="text-sm font-bold tracking-tight">{item.val}</p>
                </div>
              ))}
            </div>
          </div>

          {/* Right Column */}
          <div className="relative group">
            <div className="absolute -inset-1 bg-gradient-to-r from-cyan-500 to-purple-600 rounded-[2rem] blur opacity-20" />
            <div className="relative bg-[#0a0a0a]/60 border border-white/10 backdrop-blur-3xl p-12 rounded-[2rem] shadow-2xl">

              <div className="flex items-center justify-between mb-8">
                <div>
                  <h3 className="text-xs font-black uppercase tracking-widest text-gray-500 mb-2">
                    Live Forensics
                  </h3>
                  <div className="h-1 w-12 bg-cyan-500" />
                </div>
                <span className="text-xs font-black text-cyan-400">
                  {scanning ? "Analyzing..." : "System Idle"}
                </span>
              </div>

              <div className="relative h-2 w-full bg-white/5 rounded-full overflow-hidden">
                <div
                  className="absolute inset-y-0 left-0 bg-gradient-to-r from-cyan-500 to-purple-500 transition-all duration-200"
                  style={{ width: `${progress}%` }}
                />
              </div>

              <div className="pt-6 border-t border-white/5 mt-8 text-gray-400 text-sm">
                {progress === 100
                  ? "No critical infringements found."
                  : "Waiting for content stream..."}
              </div>

            </div>
          </div>

        </div>
      </main>
    </div>
  );
}
