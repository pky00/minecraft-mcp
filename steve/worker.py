"""STEVE-1 worker for minecraft-mcp.

Loads the STEVE-1 models on the GPU once, then waits for the game to hand it a prompt. While the
steve tool runs, the game sends a frame after every tick, and this sends back the keys and camera
movement the model chooses. The game stands in for the MineRL simulator that STEVE-1 normally
drives, so none of MineRL or MineDojo is needed.

Run it with run.cmd, after setup. Stop it with Ctrl+C.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pickle
import sys
import time
import types
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
STEVE1_DIR = os.path.join(HERE, "STEVE-1")
MINECLIP_DIR = os.path.join(HERE, "MineCLIP")
WEIGHTS = os.path.join(HERE, "weights")
sys.path.insert(0, STEVE1_DIR)


def stand_in_for_minerl():
    """Lets STEVE-1's action code load without MineRL installed.

    That code imports one MineRL module, minerl.herobraine.hero.mc, for its table of item names, and
    only a function this worker never calls reads the table. MineRL itself needs its own Java 8 build
    of Minecraft 1.16, which the game replaces here. So this puts an empty module in that one place,
    and anything that does ask it for a value gets a clear error instead of a wrong answer.
    """
    if importlib.util.find_spec("minerl") is not None:
        return

    class Missing(types.ModuleType):
        def __getattr__(self, name):
            if name.startswith("__"):
                raise AttributeError(name)
            raise RuntimeError(f"{self.__name__}.{name} was asked for, but MineRL isn't installed. See stand_in_for_minerl in worker.py.")

    parent = None
    for name in ("minerl", "minerl.herobraine", "minerl.herobraine.hero", "minerl.herobraine.hero.mc"):
        module = Missing(name)
        module.__path__ = []
        sys.modules[name] = module
        if parent is not None:
            setattr(parent, name.rsplit(".", 1)[1], module)
        parent = module


def load_mineclip_model_only():
    """Makes "mineclip" importable from the cloned source without running its top-level __init__.

    That __init__ also imports reward wrappers written for the MineDojo simulator, which isn't
    installed because the game replaces it. Registering the package by its folder leaves those
    unloaded, and the model and its helpers import as usual.
    """
    package = types.ModuleType("mineclip")
    package.__path__ = [os.path.join(MINECLIP_DIR, "mineclip")]
    sys.modules["mineclip"] = package


stand_in_for_minerl()
load_mineclip_model_only()

import numpy as np
import torch
from gym3.types import DictType
from mineclip.mineclip import MineCLIP

from steve1.config import MINECLIP_CONFIG, PRIOR_INFO
from steve1.data.text_alignment.vae import TranslatorVAE
from steve1.embed_conditioned_policy import MinecraftAgentPolicy
from steve1.MineRLConditionalAgent import MineRLConditionalAgent
from steve1.VPT.agent import ACTION_TRANSFORMER_KWARGS, AGENT_RESOLUTION, ActionTransformer, CameraHierarchicalMapping, resize_image
from steve1.VPT.lib.torch_util import set_default_torch_device

# The size the game sends, which is what MineRL renders before the model's own downscale.
FRAME_WIDTH, FRAME_HEIGHT = 640, 360
MINECLIP_MD5 = MINECLIP_CONFIG["ckpt"]["checksum"]


class GameAgent(MineRLConditionalAgent):
    """STEVE-1's agent without a MineRL environment attached.

    The parent's constructor only uses the environment to check its settings, so this builds the
    same parts directly. The game is asked to match those settings instead: FOV 70 and a 640x360 view.
    """

    def __init__(self, device, policy_kwargs, pi_head_kwargs):
        self.device = torch.device(device)
        set_default_torch_device(self.device)
        self.action_mapper = CameraHierarchicalMapping(n_camera_bins=11)
        action_space = DictType(**self.action_mapper.get_action_space_update())
        self.action_transformer = ActionTransformer(**ACTION_TRANSFORMER_KWARGS)
        self.policy = MinecraftAgentPolicy(
            policy_kwargs=policy_kwargs, pi_head_kwargs=pi_head_kwargs, action_space=action_space
        ).to(self.device)
        self.reset(cond_scale=None)
        self._dummy_first = torch.from_numpy(np.array((False,))).to(self.device)

    def load_weights(self, path):
        # weights_only refuses anything but tensors, so a tampered file can't run code here.
        state = torch.load(path, map_location=self.device, weights_only=True)
        state = {k.replace("module.policy.", ""): v for k, v in state.items()}
        self.policy.load_state_dict(state, strict=False)


def load_models(device):
    model_file = os.path.join(WEIGHTS, "2x.model")
    params = pickle.load(open(model_file, "rb"))
    policy_kwargs = params["model"]["args"]["net"]["args"]
    pi_head_kwargs = params["model"]["args"]["pi_head_opts"]
    pi_head_kwargs["temperature"] = float(pi_head_kwargs["temperature"])

    agent = GameAgent(device, policy_kwargs, pi_head_kwargs)
    agent.load_weights(os.path.join(WEIGHTS, "steve1.weights"))

    mineclip_file = os.path.join(WEIGHTS, "attn.pth")
    digest = hashlib.md5(open(mineclip_file, "rb").read()).hexdigest()
    if digest != MINECLIP_MD5:
        raise SystemExit(f"attn.pth doesn't match the checksum STEVE-1 expects ({digest}). Download it again.")
    config = {k: v for k, v in MINECLIP_CONFIG.items() if k != "ckpt"}
    mineclip = MineCLIP(**config).to(device)
    # Loaded here, not by MineCLIP's own loader, so weights_only applies to this file too.
    mineclip.load_ckpt(torch.load(mineclip_file, map_location="cpu", weights_only=True), strict=True)
    mineclip.eval()

    prior = TranslatorVAE(
        input_dim=PRIOR_INFO["mineclip_dim"], hidden_dim=PRIOR_INFO["hidden_dim"], latent_dim=PRIOR_INFO["latent_dim"]
    ).to(device)
    prior.load_state_dict(torch.load(os.path.join(WEIGHTS, "steve1_prior.pt"), map_location=device, weights_only=True))
    prior.eval()
    return agent, mineclip, prior


def embed_prompt(prompt, mineclip, prior, device):
    """Text to MineCLIP's text embedding, then through the prior to the kind of embedding the policy was trained on."""
    with torch.no_grad(), torch.autocast(device_type=device, enabled=device == "cuda"):
        text = mineclip.encode_text(prompt).detach().float()
        return prior(text.to(device)).detach().cpu().numpy()


def choose_action(agent, frame, goal, device):
    """One model step. Returns plain Python values: which keys are down, and camera [pitch, yaw] in degrees."""
    with torch.no_grad(), torch.autocast(device_type=device, enabled=device == "cuda"):
        action = agent.get_action({"pov": frame}, goal)
    out = {}
    for name, value in action.items():
        value = np.asarray(value).reshape(-1)
        out[name] = [float(v) for v in value] if name == "camera" else int(value[0])
    return out


def post(url, payload, timeout):
    request = urllib.request.Request(url, data=json.dumps(payload).encode(), headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return response.headers, response.read()


def run_job(job, url, agent, mineclip, prior, device):
    prompt = job["prompt"]
    goal = embed_prompt(prompt, mineclip, prior, device)
    agent.reset(cond_scale=job.get("cond_scale", 6.0))
    print(f'Job {job["id"]}: "{prompt}"', flush=True)

    action = None
    steps = 0
    model_seconds = 0.0
    game_seconds = 0.0
    started = time.time()
    while True:
        asked = time.time()
        headers, body = post(url, {"op": "step", "id": job["id"], "action": action}, timeout=30)
        if headers.get("X-Steve-Done") == "1":
            break
        if not body:
            # No new frame arrived in time: the game is paused, or a reflex has the controls. Ask again.
            action = None
            continue
        # The game applies the action, runs a tick and captures the next picture in this time.
        game_seconds += time.time() - asked
        frame = np.frombuffer(body, dtype=np.uint8).reshape(FRAME_HEIGHT, FRAME_WIDTH, 3)
        before = time.time()
        action = choose_action(agent, frame, goal, device)
        model_seconds += time.time() - before
        steps += 1
    elapsed = max(time.time() - started, 1e-6)
    model_ms = 1000 * model_seconds / max(steps, 1)
    game_ms = 1000 * game_seconds / max(steps, 1)
    print(f"  {steps} steps in {elapsed:.1f}s ({steps / elapsed:.1f} a second): "
          f"{model_ms:.0f} ms in the model and {game_ms:.0f} ms waiting for the game, each", flush=True)


def self_test(agent, mineclip, prior, device):
    """Runs the models on a blank frame, to check they load and to time them. Needs no game."""
    goal = embed_prompt("chop a tree", mineclip, prior, device)
    agent.reset(cond_scale=6.0)
    frame = np.zeros((FRAME_HEIGHT, FRAME_WIDTH, 3), dtype=np.uint8)
    assert resize_image(frame, AGENT_RESOLUTION).shape == (128, 128, 3)
    times = []
    action = None
    for _ in range(40):
        before = time.time()
        action = choose_action(agent, frame, goal, device)
        times.append(time.time() - before)
    steady = times[10:]
    print("goal embedding:", goal.shape, "sample action:", action)
    print(f"model step: {1000 * sum(steady) / len(steady):.1f} ms average, {1000 * max(steady):.1f} ms worst, after warm-up")
    if device == "cuda":
        print(f"GPU memory in use: {torch.cuda.max_memory_allocated() / 2**20:.0f} MB")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--url", default="http://127.0.0.1:25599/steve", help="the game's STEVE-1 endpoint")
    parser.add_argument("--self-test", action="store_true", help="load the models, time them on a blank frame, and exit")
    args = parser.parse_args()

    device = "cuda" if torch.cuda.is_available() else "cpu"
    if device == "cpu":
        print("No CUDA GPU found. The model will be far too slow on the CPU to play in real time.", flush=True)
    print(f"Loading STEVE-1 on {device}...", flush=True)
    agent, mineclip, prior = load_models(device)
    print("Models loaded.", flush=True)

    if args.self_test:
        self_test(agent, mineclip, prior, device)
        return

    print(f"Waiting for the game at {args.url}. Call the steve tool to give it a prompt.", flush=True)
    while True:
        try:
            _, body = post(args.url, {"op": "wait"}, timeout=40)
            job = json.loads(body).get("job")
            if job:
                run_job(job, args.url, agent, mineclip, prior, device)
        except (urllib.error.URLError, ConnectionError, TimeoutError):
            # The game isn't running, or is restarting. Keep trying quietly.
            time.sleep(2)
        except KeyboardInterrupt:
            print("Stopped.")
            return


if __name__ == "__main__":
    main()
