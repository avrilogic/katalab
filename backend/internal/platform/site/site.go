// Package site tells the web app what this installation offers.
package site

import (
	"context"
	"errors"
	"io/fs"
	"os"
	"path/filepath"

	pb "katalab/gen/katalab/v1"
)

// Handler implements katalabv1connect.SiteServiceHandler.
type Handler struct {
	Site *pb.GetSiteResponse
	// Tutor reports whether there is one to ask.
	Tutor func(context.Context) (bool, error)
	// Idp says what the operator's identity provider is called, and where it is if it
	// can keep accounts. An admin can connect one while the service runs.
	Idp func() (label, address string)
}

// GetSite implements katalabv1connect.SiteServiceHandler.
func (h Handler) GetSite(ctx context.Context, _ *pb.GetSiteRequest) (*pb.GetSiteResponse, error) {
	tutor, err := h.Tutor(ctx)
	if err != nil {
		return nil, err
	}
	s := h.Site
	idp, address := h.Idp()
	return &pb.GetSiteResponse{
		Guests: s.Guests, Registration: s.Registration, Google: s.Google, Mail: s.Mail, Imprint: s.Imprint, Privacy: s.Privacy, Reports: s.Reports, Idp: idp, IdpAddress: address, Tutor: tutor,
	}, nil
}

// Legal reads imprint.md and privacy.md of dir; what is not there is empty.
func Legal(dir string) (imprint, privacy string, err error) {
	if dir == "" {
		return "", "", nil
	}
	read := func(name string) string {
		b, rerr := os.ReadFile(filepath.Join(dir, name))
		if rerr != nil && !errors.Is(rerr, fs.ErrNotExist) {
			err = errors.Join(err, rerr)
		}
		return string(b)
	}
	return read("imprint.md"), read("privacy.md"), err
}
