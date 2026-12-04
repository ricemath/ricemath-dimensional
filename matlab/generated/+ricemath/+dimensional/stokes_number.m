function varargout = stokes_number(varargin)
% STOKES_NUMBER Call the C stokes_number function.
% Usage: out = ricemath.dimensional.stokes_number(tau, v, l)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('stokes_number', varargin{:});
end
