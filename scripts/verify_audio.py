from pathlib import Path
import wave, array
names=["shot","auto","energy","boom","horn","reward","win","loss","music-garage","music-drive","music-boss"]
for name in names:
    with wave.open(str(Path("assets/audio")/(name+".wav")),"rb") as f:
        assert f.getnchannels()==1 and f.getsampwidth()==2 and f.getframerate()>=16000
        frames=f.getnframes();data=array.array("h",f.readframes(frames))
        assert len(data)==frames and max(abs(x) for x in data)>100
        assert max(abs(x) for x in data)<32767
        if name.startswith("music-"): assert frames/f.getframerate()>=8
        print("AUDIO_OK",name,round(frames/f.getframerate(),2))
