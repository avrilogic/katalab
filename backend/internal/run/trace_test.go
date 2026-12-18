package run

import (
	"strings"
	"testing"
)

const first = `{"l":3,"r":{"rax":"0","rbx":"0","rcx":"0","rdx":"0","rsi":"0","rdi":"0","rbp":"0","rsp":"7ffd0010","r8":"0","r9":"0","r10":"0","r11":"0","r12":"0","r13":"0","r14":"0","r15":"0","rip":"401000"},"f":"202","m":{"7ffd0010":"1"}}`

func TestParseTrace(t *testing.T) {
	good := "{\"v\":1}\n" + first + "\n" + `{"l":4,"r":{"rcx":"5","rip":"401005"}}` + "\n" + `{"l":5,"r":{"rip":"401007"},"f":"246","m":{"7ffd0008":"401020"}}` + "\n" + `{"end":"SIGSEGV","steps":3}` + "\n"
	tr := ParseTrace(good, 10)
	if tr == nil || len(tr.Steps) != 3 || tr.End != "SIGSEGV" || tr.Steps[1].Registers["rcx"] != 5 || *tr.Steps[2].Flags != 0x246 ||
		tr.Steps[2].Stack[0x7ffd0008] != 0x401020 || tr.Steps[1].Flags != nil {
		t.Fatalf("%+v", tr)
	}
	// Broken off by a time limit: no end, still a trace.
	if tr := ParseTrace("{\"v\":1}\n"+first+"\n", 10); tr == nil || tr.End != "" {
		t.Errorf("without an end: %+v", tr)
	}
	for name, bad := range map[string]string{
		"no header":        first + "\n",
		"empty":            "{\"v\":1}\n",
		"line too far":     "{\"v\":1}\n" + strings.Replace(first, `"l":3`, `"l":11`, 1) + "\n",
		"unknown register": "{\"v\":1}\n" + first + "\n" + `{"l":4,"r":{"cr3":"5"}}` + "\n",
		"not hex":          "{\"v\":1}\n" + first + "\n" + `{"l":4,"r":{"rax":"zz"}}` + "\n",
		"too long":         "{\"v\":1}\n" + first + "\n" + `{"l":4,"r":{"rax":"11112222333344445"}}` + "\n",
		"first incomplete": "{\"v\":1}\n" + `{"l":3,"r":{"rax":"0"},"f":"202"}` + "\n",
		"wrong count":      "{\"v\":1}\n" + first + "\n" + `{"end":"exit","steps":2}` + "\n",
		"after the end":    "{\"v\":1}\n" + first + "\n" + `{"end":"exit","steps":1}` + "\n" + first + "\n",
		"a strange end":    "{\"v\":1}\n" + first + "\n" + `{"end":"<b>","steps":1}` + "\n",
		"script":           "{\"v\":1}\n<script>",
		"too many words":   "{\"v\":1}\n" + strings.Replace(first, `"m":{"7ffd0010":"1"}`, `"m":{"1":"1","2":"1","3":"1","4":"1","5":"1","6":"1","7":"1","8":"1","9":"1","a":"1","b":"1","c":"1","d":"1","e":"1","f":"1","10":"1","11":"1"}`, 1) + "\n",
	} {
		if tr := ParseTrace(bad, 10); tr != nil {
			t.Errorf("%s: %+v", name, tr)
		}
	}
	var many strings.Builder
	many.WriteString("{\"v\":1}\n" + first + "\n")
	for range MaxTraceSteps {
		many.WriteString(`{"l":4,"r":{}}` + "\n")
	}
	if ParseTrace(many.String(), 10) != nil {
		t.Error("more than the steps allowed")
	}
}
