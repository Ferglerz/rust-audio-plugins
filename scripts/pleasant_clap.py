"""Headless CLAP host for release checks and benchmarks."""
import time
import ctypes as C
import json
import pathlib
import sys

P, U, I, D, B = C.c_void_p, C.c_uint32, C.c_int32, C.c_double, C.c_bool
F = C.CFUNCTYPE
class Version(C.Structure):
    _fields_ = [(n, U) for n in ('major', 'minor', 'revision')]
class Header(C.Structure):
    _fields_ = [('size',U),('time',U),('space',C.c_uint16),('type',C.c_uint16),('flags',U)]
class Transport(C.Structure):
    _fields_ = [('header',Header),('flags',U),('beats',C.c_int64),('seconds',C.c_int64),
                ('tempo',D),('tempo_inc',D),('loop_start_beats',C.c_int64),('loop_end_beats',C.c_int64),
                ('loop_start_seconds',C.c_int64),('loop_end_seconds',C.c_int64),('bar_start',C.c_int64),
                ('bar_number',I),('tsig_num',C.c_uint16),('tsig_denom',C.c_uint16)]
class Midi(C.Structure):
    _fields_ = [('header',Header),('port',C.c_uint16),('data',C.c_uint8*3)]
class Note(C.Structure):
    _fields_ = [('header',Header),('id',I),('port',C.c_int16),('channel',C.c_int16),('note',C.c_int16),('velocity',D)]
class ParamEvent(C.Structure):
    _fields_ = [('header',Header),('id',U),('cookie',P),('note_id',I),('port',C.c_int16),('channel',C.c_int16),('key',C.c_int16),('value',D)]
class InEvents(C.Structure):
    _fields_ = [('ctx',P),('size',F(U,P)),('get',F(P,P,U))]
class OutEvents(C.Structure):
    _fields_ = [('ctx',P),('push',F(B,P,P))]
class Audio(C.Structure):
    _fields_ = [('data32',C.POINTER(C.POINTER(C.c_float))),('data64',P),('channels',U),('latency',U),('constant',C.c_uint64)]
class Process(C.Structure):
    _fields_ = [('steady',C.c_int64),('frames',U),('transport',P),('inputs',C.POINTER(Audio)),('outputs',C.POINTER(Audio)),('input_count',U),('output_count',U),('in_events',C.POINTER(InEvents)),('out_events',C.POINTER(OutEvents))]
class Plugin(C.Structure):
    _fields_ = [('descriptor',P),('data',P),('init',F(B,P)),('destroy',F(None,P)),('activate',F(B,P,D,U,U)),('deactivate',F(None,P)),('start',F(B,P)),('stop',F(None,P)),('reset',F(None,P)),('process',F(I,P,C.POINTER(Process))),('extension',F(P,P,C.c_char_p)),('main',F(None,P))]
class Host(C.Structure):
    _fields_ = [('version',Version),('data',P),('name',C.c_char_p),('vendor',C.c_char_p),('url',C.c_char_p),('release',C.c_char_p),('extension',F(P,P,C.c_char_p)),('restart',F(None,P)),('process',F(None,P)),('callback',F(None,P))]
class Entry(C.Structure):
    _fields_ = [('version',Version),('init',F(B,C.c_char_p)),('deinit',F(None)),('factory',F(P,C.c_char_p))]
class Render(C.Structure):
    _fields_ = [('hard_realtime', F(B, P)), ('set', F(B, P, I))]
class Factory(C.Structure):
    _fields_ = [('count',F(U,P)),('descriptor',F(P,P,U)),('create',F(P,P,C.POINTER(Host),C.c_char_p))]
class ParamInfo(C.Structure):
    _fields_ = [('id',U),('flags',U),('cookie',P),('name',C.c_char*256),('module',C.c_char*1024),('minimum',D),('maximum',D),('default',D)]
class InputStream(C.Structure):
    _fields_ = [('ctx',P),('read',F(C.c_int64,P,P,C.c_uint64))]
class OutputStream(C.Structure):
    _fields_ = [('ctx',P),('write',F(C.c_int64,P,P,C.c_uint64))]
class StateExtension(C.Structure):
    _fields_ = [('save',F(B,P,C.POINTER(OutputStream))),('load',F(B,P,C.POINTER(InputStream)))]
class Params(C.Structure):
    _fields_ = [('count',F(U,P)),('info',F(B,P,U,C.POINTER(ParamInfo))),('value',P),('to_text',P),('from_text',P),('flush',F(None,P,C.POINTER(InEvents),C.POINTER(OutEvents)))]

def midi(time,status,a,b=0):
    return Midi(Header(C.sizeof(Midi),time,0,10,0),0,(C.c_uint8*3)(status,a,b))

def decode(blob):
    header=Header.from_buffer_copy(blob)
    if header.type in (0,1):
        n=Note.from_buffer_copy(blob)
        return ('on' if header.type==0 else 'off',header.time,n.channel,n.note,n.velocity)
    if header.type==10:
        m=Midi.from_buffer_copy(blob); status,a,b=m.data
        kind=status & 0xf0
        if kind in (0x90,0x80):
            return ('on' if kind==0x90 and b else 'off',header.time,status&15,a,b/127)
        return ('midi',header.time,status,a,b)
    return ('other',header.time,header.type)

class Harness:
    def __init__(self,path,plugin_id,rate=48000.,max_frames=512):
        self.rate,self.max_frames=rate,max_frames
        self.library=C.CDLL(str(path));self.entry=Entry.in_dll(self.library,'clap_entry')
        assert self.entry.init(str(path).encode())
        self.factory_ptr=self.entry.factory(b'clap.plugin-factory')
        self.factory=C.cast(self.factory_ptr,C.POINTER(Factory)).contents
        self.host=Host(Version(1,2,0),None,b'Pleasant test host',b'Fergler',b'',b'1',F(P,P,C.c_char_p)(lambda *_:None),F(None,P)(lambda *_:None),F(None,P)(lambda *_:None),F(None,P)(lambda *_:None))
        self.ptr=self.factory.create(self.factory_ptr,C.byref(self.host),plugin_id);assert self.ptr
        self.plugin=C.cast(self.ptr,C.POINTER(Plugin)).contents;assert self.plugin.init(self.ptr)
        self.params=C.cast(self.plugin.extension(self.ptr,b'clap.params'),C.POINTER(Params)).contents
        self.ids={}
        for index in range(self.params.count(self.ptr)):
            info=ParamInfo();assert self.params.info(self.ptr,index,C.byref(info));self.ids[info.name.decode()]=info.id
        assert self.plugin.activate(self.ptr,self.rate,1,self.max_frames);assert self.plugin.start(self.ptr)
        self.time=0
        self.transport=None
        self.baseline_state=self.save_state()
    def close(self):
        self.plugin.stop(self.ptr);self.plugin.deactivate(self.ptr);self.plugin.destroy(self.ptr);self.entry.deinit()
    def save_state(self):
        extension=C.cast(self.plugin.extension(self.ptr,b'clap.state'),C.POINTER(StateExtension)).contents
        chunks=[]
        def write(_,data,size):
            chunks.append(C.string_at(data,size));return size
        stream=OutputStream(None,F(C.c_int64,P,P,C.c_uint64)(write))
        assert extension.save(self.ptr,C.byref(stream))
        blob=b''.join(chunks)
        assert int.from_bytes(blob[:8],'little')==len(blob)-8
        return json.loads(blob[8:])
    def load_state(self,state):
        self.plugin.stop(self.ptr);self.plugin.deactivate(self.ptr)
        extension=C.cast(self.plugin.extension(self.ptr,b'clap.state'),C.POINTER(StateExtension)).contents
        payload=json.dumps(state).encode();blob=len(payload).to_bytes(8,'little')+payload;offset=0
        def read(_,dest,size):
            nonlocal offset
            chunk=blob[offset:offset+size];C.memmove(dest,chunk,len(chunk));offset+=len(chunk);return len(chunk)
        stream=InputStream(None,F(C.c_int64,P,P,C.c_uint64)(read))
        assert extension.load(self.ptr,C.byref(stream))
        assert self.plugin.activate(self.ptr,self.rate,1,self.max_frames);assert self.plugin.start(self.ptr)
        self.time=0
    def parameter(self,name,value,time=0):
        return ParamEvent(Header(C.sizeof(ParamEvent),time,0,5,0),self.ids[name],None,-1,-1,-1,-1,value)
    def run(self,events=(),frames=256):
        events=sorted(events,key=lambda e:e.header.time);captured=[]
        inputs=InEvents(None,F(U,P)(lambda _:len(events)),F(P,P,U)(lambda _,i:C.addressof(events[i])))
        def push(_,event):
            h=C.cast(event,C.POINTER(Header)).contents
            captured.append(C.string_at(event,h.size));return True
        outputs=OutEvents(None,F(B,P,P)(push))
        samples=[(C.c_float*frames)(*(0.125 if ch==0 else -0.25 for _ in range(frames))) for ch in range(2)]
        rendered=[(C.c_float*frames)() for _ in range(2)]
        in_ptrs=(C.POINTER(C.c_float)*2)(*samples);out_ptrs=(C.POINTER(C.c_float)*2)(*rendered)
        audio_in=Audio(in_ptrs,None,2,0,0);audio_out=Audio(out_ptrs,None,2,0,0)
        process=Process(self.time,frames,C.addressof(self.transport) if self.transport is not None else None,C.pointer(audio_in),C.pointer(audio_out),1,1,C.pointer(inputs),C.pointer(outputs))
        self.status=self.plugin.process(self.ptr,C.byref(process))
        assert self.status!=0
        self.time+=frames
        assert list(rendered[0])==list(samples[0]) and list(rendered[1])==list(samples[1]),'audio passthrough changed'
        result=list(map(decode,captured))
        assert all(0<=e[1]<frames for e in result),'out-of-block output event'
        return result

def state_value(state,key,value):
    """Edit the typed value already present in NIH-plug's saved state."""
    assert key in state['params'],('missing state parameter',key)
    tagged=state['params'][key]
    assert len(tagged)==1,(key,tagged)
    state['params'][key]={next(iter(tagged)):value}

def block(h, frames=128, stimulus=0, events=(), synth=False, signal=None):
    """Process one stereo block and time only the native call, including event callbacks."""
    if signal is None:
        signal = [0.] * frames
    assert len(signal) == frames and 0 < frames <= h.max_frames
    events = sorted(events, key=lambda event: event.header.time)
    assert all(e.header.time < frames for e in events)
    inputs = InEvents(None, F(U, P)(lambda _: len(events)),
                      F(P, P, U)(lambda _, i: C.addressof(events[i])))
    captured = []

    def push(_, event):
        header = C.cast(event, C.POINTER(Header)).contents
        captured.append(C.string_at(event, header.size))
        return True

    outputs = OutEvents(None, F(B, P, P)(push))
    source = [(C.c_float * frames)(*signal) for _ in range(2)]
    if stimulus:
        source[0][16] = stimulus
    rendered = [(C.c_float * frames)() for _ in range(2)]
    pointers = C.POINTER(C.c_float) * 2
    audio_in = Audio(pointers(*source), None, 2, 0, 0)
    audio_out = Audio(pointers(*rendered), None, 2, 0, 0)
    process = Process(h.time, frames, None, None if synth else C.pointer(audio_in),
                      C.pointer(audio_out), 0 if synth else 1, 1, C.pointer(inputs), C.pointer(outputs))
    start = time.perf_counter_ns()
    cpu = time.thread_time_ns()
    status = h.plugin.process(h.ptr, C.byref(process))
    h.cpu_ns = time.thread_time_ns() - cpu
    h.wall_ns = time.perf_counter_ns() - start
    h.time += frames
    assert status != 0
    decoded = list(map(decode, captured))
    assert all(e[1] < frames for e in decoded)
    return status, rendered, decoded


class Size(C.Structure):
    _fields_ = [('get', F(U, P))]


def samples(h, extension):
    ext = h.plugin.extension(h.ptr, ('clap.' + extension).encode())
    return C.cast(ext, C.POINTER(Size)).contents.get(h.ptr) if ext else None
