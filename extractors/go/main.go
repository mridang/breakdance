// Command apijson prints the API of Go packages as JSON.
// Usage: apijson [-C dir] [-include-unexported=false] [patterns...]   (default pattern ./...)
// By default unexported symbols and internal/ packages are included, each tagged with a
// per-symbol "visibility" (public|internal|private) and "exported", so API leaks are detectable.
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"go/ast"
	"go/doc"
	"go/token"
	"go/types"
	"os"
	"sort"
	"strings"

	"golang.org/x/tools/go/packages"
)

type Param struct {
	Name string `json:"name,omitempty"`
	Type string `json:"type"`
}
type Sig struct {
	TypeParams []Param `json:"typeParams,omitempty"`
	Params     []Param `json:"params"`
	Results    []Param `json:"results"`
	Variadic   bool    `json:"variadic,omitempty"`
}
type Func struct {
	Name       string `json:"name"`
	Recv       string `json:"recv,omitempty"`
	PtrRecv    bool   `json:"ptrRecv,omitempty"`
	Sig        Sig    `json:"sig"`
	Deprecated string `json:"deprecated,omitempty"`
	Doc        string `json:"doc,omitempty"`
	Visibility string `json:"visibility,omitempty"`
	Exported   *bool  `json:"exported,omitempty"`
}
type Field struct {
	Name       string `json:"name"`
	Type       string `json:"type"`
	Tag        string `json:"tag,omitempty"`
	Embedded   bool   `json:"embedded,omitempty"`
	Visibility string `json:"visibility,omitempty"`
	Exported   *bool  `json:"exported,omitempty"`
}
type Type struct {
	Name       string   `json:"name"`
	Kind       string   `json:"kind"` // struct|interface|alias|defined
	TypeParams []Param  `json:"typeParams,omitempty"`
	Underlying string   `json:"underlying,omitempty"`
	AliasOf    string   `json:"aliasOf,omitempty"`
	Fields     []Field  `json:"fields,omitempty"`
	Embeds     []string `json:"embeds,omitempty"` // embedded interfaces / constraint unions
	IfaceMeths []Func   `json:"interfaceMethods,omitempty"`
	Methods    []Func   `json:"methods,omitempty"` // declared + promoted (promoted flagged)
	Deprecated string   `json:"deprecated,omitempty"`
	Doc        string   `json:"doc,omitempty"`
	Visibility string   `json:"visibility,omitempty"`
	Exported   *bool    `json:"exported,omitempty"`
}
type Value struct {
	Name       string `json:"name"`
	Kind       string `json:"kind"` // const|var
	Type       string `json:"type"`
	Value      string `json:"value,omitempty"`
	Deprecated string `json:"deprecated,omitempty"`
	Doc        string `json:"doc,omitempty"`
	Visibility string `json:"visibility,omitempty"`
	Exported   *bool  `json:"exported,omitempty"`
}
type Pkg struct {
	ImportPath string  `json:"importPath"`
	Name       string  `json:"name"`
	Doc        string  `json:"doc,omitempty"`
	Visibility string  `json:"visibility,omitempty"`
	Types      []Type  `json:"types,omitempty"`
	Funcs      []Func  `json:"funcs,omitempty"`
	Values     []Value `json:"values,omitempty"`
}
type Out struct {
	Module   string `json:"module"`
	GoOS     string `json:"goos"`
	GoArch   string `json:"goarch"`
	Tags     string `json:"tags"`
	Packages []Pkg  `json:"packages"`
}

func main() {
	dir := flag.String("C", ".", "module dir")
	tags := flag.String("tags", "", "build tags")
	include := flag.Bool("include-unexported", true, "also emit unexported symbols and internal/ packages")
	flag.Parse()
	pats := flag.Args()
	if len(pats) == 0 {
		pats = []string{"./..."}
	}
	cfg := &packages.Config{Dir: *dir, Mode: packages.LoadAllSyntax, Fset: token.NewFileSet()}
	if *tags != "" {
		cfg.BuildFlags = []string{"-tags=" + *tags}
	}
	pkgs, err := packages.Load(cfg, pats...)
	if err != nil {
		fatal(err)
	}
	out := Out{GoOS: env("GOOS"), GoArch: env("GOARCH"), Tags: *tags}
	for _, p := range pkgs {
		if len(p.Errors) > 0 {
			fmt.Fprintln(os.Stderr, "warn:", p.PkgPath, p.Errors[0])
		}
		if (!*include && isInternal(p.PkgPath)) || p.Name == "main" || p.Types == nil {
			continue // not importable API
		}
		if p.Module != nil {
			out.Module = p.Module.Path
		}
		out.Packages = append(out.Packages, extract(p, *include))
	}
	sort.Slice(out.Packages, func(i, j int) bool { return out.Packages[i].ImportPath < out.Packages[j].ImportPath })
	enc := json.NewEncoder(os.Stdout)
	enc.SetIndent("", " ")
	if err := enc.Encode(out); err != nil {
		fatal(err)
	}
}

func env(k string) string {
	if v := os.Getenv(k); v != "" {
		return v
	}
	return "host"
}
func fatal(e error) { fmt.Fprintln(os.Stderr, e); os.Exit(1) }

func isInternal(path string) bool { return strings.Contains("/"+path+"/", "/internal/") }

func extract(p *packages.Package, include bool) Pkg {
	internalPkg := isInternal(p.PkgPath)
	// vis reports the visibility and exported flag of a name declared in this package.
	vis := func(name string) (string, *bool) {
		e := ast.IsExported(name)
		v := "public"
		switch {
		case !e:
			v = "private"
		case internalPkg:
			v = "internal"
		}
		return v, &e
	}
	mode := doc.Mode(0)
	if include {
		mode = doc.AllDecls
	}
	keep := func(name string) bool { return include || ast.IsExported(name) }
	q := func(pk *types.Package) string { return pk.Path() }
	ts := func(t types.Type) string { return types.TypeString(t, q) }
	var files []*ast.File
	files = append(files, p.Syntax...)
	d, _ := doc.NewFromFiles(p.Fset, files, p.PkgPath, mode)
	res := Pkg{ImportPath: p.PkgPath, Name: p.Name, Doc: d.Doc, Visibility: "public"}
	if internalPkg {
		res.Visibility = "internal"
	}
	dep := func(s string) string {
		for _, para := range strings.Split(s, "\n\n") {
			if strings.HasPrefix(para, "Deprecated:") {
				return strings.TrimSpace(strings.TrimPrefix(para, "Deprecated:"))
			}
		}
		return ""
	}
	tparams := func(l *types.TypeParamList) (r []Param) {
		for i := 0; l != nil && i < l.Len(); i++ {
			r = append(r, Param{l.At(i).Obj().Name(), ts(l.At(i).Constraint())})
		}
		return
	}
	sig := func(s *types.Signature) Sig {
		o := Sig{Variadic: s.Variadic(), Params: []Param{}, Results: []Param{}, TypeParams: tparams(s.TypeParams())}
		for i := 0; i < s.Params().Len(); i++ {
			v := s.Params().At(i)
			o.Params = append(o.Params, Param{v.Name(), ts(v.Type())})
		}
		for i := 0; i < s.Results().Len(); i++ {
			v := s.Results().At(i)
			o.Results = append(o.Results, Param{v.Name(), ts(v.Type())})
		}
		return o
	}
	fn := func(o *types.Func, docs string) Func {
		s := o.Type().(*types.Signature)
		f := Func{Name: o.Name(), Sig: sig(s), Doc: docs, Deprecated: dep(docs)}
		f.Visibility, f.Exported = vis(o.Name())
		if r := s.Recv(); r != nil {
			f.Recv = ts(r.Type())
			_, f.PtrRecv = r.Type().(*types.Pointer)
		}
		return f
	}
	vals := func(vs []*doc.Value, kind string) {
		for _, v := range vs {
			for _, n := range v.Names {
				if !keep(n) || n == "_" {
					continue
				}
				o := p.Types.Scope().Lookup(n)
				val := Value{Name: n, Kind: kind, Type: ts(o.Type()), Doc: v.Doc, Deprecated: dep(v.Doc)}
				val.Visibility, val.Exported = vis(n)
				if c, ok := o.(*types.Const); ok {
					val.Value = c.Val().ExactString()
				}
				res.Values = append(res.Values, val)
			}
		}
	}
	vals(d.Consts, "const")
	vals(d.Vars, "var")
	for _, f := range d.Funcs {
		if o, ok := p.Types.Scope().Lookup(f.Name).(*types.Func); ok && keep(f.Name) {
			res.Funcs = append(res.Funcs, fn(o, f.Doc))
		}
	}
	for _, t := range d.Types {
		vals(t.Consts, "const")
		vals(t.Vars, "var")
		for _, f := range t.Funcs { // constructors
			if o, ok := p.Types.Scope().Lookup(f.Name).(*types.Func); ok && keep(f.Name) {
				res.Funcs = append(res.Funcs, fn(o, f.Doc))
			}
		}
		tn, ok := p.Types.Scope().Lookup(t.Name).(*types.TypeName)
		if !ok || !keep(t.Name) {
			continue
		}
		T := Type{Name: t.Name, Doc: t.Doc, Deprecated: dep(t.Doc), Kind: "defined"}
		T.Visibility, T.Exported = vis(t.Name)
		named, isNamed := tn.Type().(*types.Named)
		if tn.IsAlias() {
			T.Kind, T.AliasOf = "alias", ts(types.Unalias(tn.Type()))
		}
		if isNamed {
			T.TypeParams = tparams(named.TypeParams())
		}
		u := tn.Type().Underlying()
		T.Underlying = ts(u)
		switch u := u.(type) {
		case *types.Struct:
			if !tn.IsAlias() {
				T.Kind = "struct"
			}
			T.Underlying = ""
			for i := 0; i < u.NumFields(); i++ {
				f := u.Field(i)
				if keep(f.Name()) {
					fv, fe := vis(f.Name())
					T.Fields = append(T.Fields, Field{f.Name(), ts(f.Type()), u.Tag(i), f.Embedded(), fv, fe})
				}
			}
		case *types.Interface:
			if !tn.IsAlias() {
				T.Kind = "interface"
			}
			T.Underlying = ""
			for i := 0; i < u.NumEmbeddeds(); i++ {
				T.Embeds = append(T.Embeds, ts(u.EmbeddedType(i)))
			}
			for i := 0; i < u.NumExplicitMethods(); i++ {
				if m := u.ExplicitMethod(i); keep(m.Name()) {
					T.IfaceMeths = append(T.IfaceMeths, fn(m, ""))
				}
			}
		}
		if !tn.IsAlias() {
			declared := map[string]string{}
			for _, m := range t.Methods {
				declared[m.Name] = m.Doc
			}
			if _, isIface := u.(*types.Interface); !isIface {
				ms := types.NewMethodSet(types.NewPointer(tn.Type()))
				for i := 0; i < ms.Len(); i++ {
					m, _ := ms.At(i).Obj().(*types.Func)
					if m == nil || !keep(m.Name()) {
						continue
					}
					f := fn(m, declared[m.Name()])
					T.Methods = append(T.Methods, f)
				}
			}
		}
		res.Types = append(res.Types, T)
	}
	sort.Slice(res.Types, func(i, j int) bool { return res.Types[i].Name < res.Types[j].Name })
	sort.Slice(res.Funcs, func(i, j int) bool { return res.Funcs[i].Name < res.Funcs[j].Name })
	sort.Slice(res.Values, func(i, j int) bool { return res.Values[i].Name < res.Values[j].Name })
	return res
}
